import test from 'node:test';
import assert from 'node:assert/strict';
import { build } from 'esbuild';

const output = await build({ entryPoints: ['src/core/archery-connection.ts'], bundle: true, platform: 'node', format: 'esm', write: false, logLevel: 'silent' });
const { archeryTableQuery, decodeArcheryParams, encodeArcheryParams, validateArcheryUrl, validateArcheryConnection } = await import(`data:text/javascript;base64,${Buffer.from(output.outputFiles[0].text).toString('base64')}`);
const valid = { host: 'https://archery.example.com/deployed/', user: 'ldap-user', instanceName: 'actual-instance', queryLimit: '1000' };

test('SQL Server 表查询使用真实字段投影、主键排序和名称转义', () => {
  const metadata = { schema: 'Odd.Schema', table: 'Ta]ble', columns: [{ name: 'ID', primary_key: true }, { name: 'display.name', primary_key: false }] };
  assert.equal(archeryTableQuery(metadata), 'SELECT [ID], [display.name] FROM [Odd.Schema].[Ta]]ble] ORDER BY [ID];');
  assert.equal(archeryTableQuery({ ...metadata, columns: [{ name: 'ID', primary_key: false }] }), 'SELECT [ID] FROM [Odd.Schema].[Ta]]ble];');
  assert.throws(() => archeryTableQuery({ ...metadata, columns: [] }), /没有可见字段/);
  assert.throws(() => archeryTableQuery({ ...metadata, table: 'unsafe\nname' }), /名称无效/);
  const injected = archeryTableQuery({ ...metadata, table: 't]; DELETE FROM t;--' });
  assert.ok(injected.includes('[t]]; DELETE FROM t;--]'));
});

test('new Archery params default to 1000 rows and require a real instance name', () => {
  assert.deepEqual(decodeArcheryParams(''), { instanceName: '', queryLimit: '1000', warning: null });
  assert.equal(validateArcheryConnection({ ...valid, ...decodeArcheryParams('') }).field, 'instanceName');
});

test('JSON and key=value saved configs refill identically', () => {
  for (const raw of ['{"instance_name":"实际实例","query_limit":500}', 'instance_name=实际实例;query_limit=500', 'INSTANCE_NAME=实际实例&QUERY_LIMIT=500']) {
    const decoded = decodeArcheryParams(raw);
    assert.deepEqual(decoded, { instanceName: '实际实例', queryLimit: '500', warning: null });
    assert.equal(encodeArcheryParams(decoded), '{"instance_name":"实际实例","query_limit":500}');
  }
  assert.equal(decodeArcheryParams('instance_name=i').queryLimit, '1000');
});

test('unsupported legacy secrets and options never enter the dedicated encoding', () => {
  for (const raw of ['{"instance_name":"i","password":"secret","token":"token-value","query_limit":5}', 'instance_name=i;query_limit=5;sessionid=secret;keep_alive=true']) {
    const decoded = decodeArcheryParams(raw);
    assert.match(decoded.warning, /不支持的旧参数/);
    assert.deepEqual(JSON.parse(encodeArcheryParams({ ...decoded, password: 'another-secret' })), { instance_name: 'i', query_limit: 5 });
    assert.doesNotMatch(encodeArcheryParams(decoded), /secret|password|token|session|keep_alive/);
  }
});

for (const raw of ['{"instance_name":', 'broken-token', 'instance_name=a;INSTANCE_NAME=b', '["bad"]']) {
  test(`malformed legacy config cannot be silently treated as valid: ${raw}`, () => {
    const decoded = decodeArcheryParams(raw);
    assert.ok(decoded.warning);
    assert.equal(validateArcheryConnection({ ...valid, ...decoded }).field, 'instanceName');
  });
}

for (const url of ['https://archery.example.com', 'HTTPS://archery.example.com/prefix/', 'https://archery.example.com:8443/prefix/', 'http://127.0.0.1:8080/prefix/', 'http://127.12.34.56/', 'http://[::1]:8000/prefix/']) {
  test(`accept complete Archery URL: ${url}`, () => assert.equal(validateArcheryUrl(url), null));
}
for (const url of ['', 'archery.example.com', 'https:/archery.example.com', 'ftp://archery.example.com', 'http://archery.example.com', 'http://localhost', 'http://127.1', 'http://2130706433', 'http://0x7f000001', 'http://[::ffff:127.0.0.1]', 'http://127.0.0.999', 'https://user:secret@archery.example.com', 'https://archery.example.com/prefix/?token=secret', 'https://archery.example.com/#secret', 'https://archery.example.com?', 'https://archery.example.com#']) {
  test(`reject unsafe or invalid Archery URL: ${url}`, () => assert.ok(validateArcheryUrl(url)));
}
for (const url of ['https://archery.example.com/a\\b', 'https://archery.exa\tmple.com', 'https://archery.example.com/a\nb', 'https://archery.example.com/a\rb', 'https://archery.example.com/a\u007fb', 'https://archery.example.com/a\u0085b']) {
  test(`reject URL characters before browser normalization: ${JSON.stringify(url)}`, () => assert.match(validateArcheryUrl(url), /控制字符或反斜线/));
}
for (const queryLimit of ['', ' ', '0', '10001', '-1', '1.5', '1e3', 'NaN', 'Infinity']) {
  test(`reject invalid query limit: ${JSON.stringify(queryLimit)}`, () => assert.equal(validateArcheryConnection({ ...valid, queryLimit }).field, 'queryLimit'));
}
for (const queryLimit of ['1', '1000', '10000']) {
  test(`accept query limit boundary: ${queryLimit}`, () => assert.equal(validateArcheryConnection({ ...valid, queryLimit }), null));
}

test('validation points at URL, LDAP account and instance before row limit', () => {
  assert.equal(validateArcheryConnection({ ...valid, host: '' }).field, 'host');
  assert.equal(validateArcheryConnection({ ...valid, user: ' ' }).field, 'user');
  assert.equal(validateArcheryConnection({ ...valid, instanceName: ' ' }).field, 'instanceName');
  assert.equal(validateArcheryConnection({ ...valid, instanceName: 'a'.repeat(257) }).field, 'instanceName');
  assert.equal(validateArcheryConnection({ ...valid, instanceName: 'a'.repeat(256) }), null);
  assert.equal(validateArcheryConnection({ ...valid, instanceName: '实'.repeat(86) }).field, 'instanceName');
  assert.equal(validateArcheryConnection({ ...valid, instanceName: 'unsafe\nname' }).field, 'instanceName');
});

test('max is a distinct saved mode and round-trips without becoming zero, null or NaN', () => {
  for (const queryLimit of ['max', 'MAX', ' max ']) {
    assert.equal(validateArcheryConnection({ ...valid, queryLimit }), null);
    const encoded = encodeArcheryParams({ ...valid, queryLimit });
    assert.deepEqual(JSON.parse(encoded), { instance_name: 'actual-instance', query_limit: 'max' });
    assert.equal(decodeArcheryParams(encoded).queryLimit, 'max');
  }
  assert.equal(decodeArcheryParams('instance_name=i;query_limit=max').queryLimit, 'max');
});
