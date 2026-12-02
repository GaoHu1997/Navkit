// Real browser + production dialog. Only IPC and the long UI deadline are controlled.
import assert from 'node:assert/strict';
import test from 'node:test';
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { buildSync } from 'esbuild';
import { chromium } from 'playwright-core';

const root = new URL('../../', import.meta.url);
const bundle = buildSync({
  stdin: { contents: `export { openConnectionDialog } from './src/dialogs/ConnectionDialog'; export { driverApi } from './src/core/api';`, resolveDir: fileURLToPath(root) },
  bundle: true, write: false, platform: 'browser', format: 'iife', globalName: 'connectionUI',
  loader: { '.svg': 'dataurl', '.png': 'dataurl' }, logLevel: 'silent',
}).outputFiles[0].text;
const css = await readFile(new URL('src/styles/base.css', root), 'utf8');

async function withPage(run) {
  const browser = await chromium.launch({ executablePath: process.env.BROWSER_EXE || 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true });
  try {
    const page = await browser.newPage();
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.setContent('<!doctype html><html><body><button id="opener">新建</button></body></html>');
    await page.addStyleTag({ content: css });
    await page.evaluate(() => {
      window.__PREVIEW_MOCK__ = { list_driver_statuses: () => [] };
      window.calls = []; window.pending = []; window.saves = [];
      const nativeTimeout = window.setTimeout;
      // Opt-in deterministic expiry; production deadlines remain unmodified.
      window.setTimeout = (fn, ms, ...args) => nativeTimeout(fn, window.fastDeadline && ms === 32000 ? 60 : ms, ...args);
    });
    await page.addScriptTag({ content: bundle });
    await page.evaluate(() => {
      connectionUI.driverApi.testConnection = (...args) => {
        calls.push(args); return new Promise((resolve, reject) => pending.push({ resolve, reject }));
      };
      connectionUI.driverApi.options = async () => [];
      window.openForm = (existing = null, kind = 'mysql') => {
        document.querySelector('#opener').focus();
        window.dialog = connectionUI.openConnectionDialog(existing, [], value => saves.push(value), kind);
      };
      window.saved = { id: 'saved', name: 'QA', kind: 'mysql', host: 'localhost', port: 3306, user: 'root', password: 'ciphertext', database: '', file: '', params: '', group: '', read_only: false, keep_alive: false };
      openForm();
    });
    await run(page);
    assert.deepEqual(errors, [], 'No uncaught browser errors');
  } finally { await browser.close(); }
}
const status = page => page.getByRole('status');
const testButton = page => page.getByRole('button', { name: '测试连接', exact: true });
for (const kind of ['kingbase', 'clickhouse', 'tidb']) {
  test(`${kind} password supports typing, select-all replacement and draft preservation`, () => withPage(async page => {
    await page.evaluate(kind => { dialog.close(); openForm(null, kind); }, kind);
    const password = page.getByLabel('密码', { exact: true });
    assert.equal(await password.getAttribute('type'), 'password');
    await password.click(); await password.pressSequentially('first-secret_123');
    assert.equal(await password.inputValue(), 'first-secret_123');
    await password.press('ControlOrMeta+A'); await password.pressSequentially('replacement-secret_456');
    assert.equal(await password.inputValue(), 'replacement-secret_456');
    await page.getByRole('tab', { name: '高级', exact: true }).click();
    await page.getByRole('tab', { name: '常规', exact: true }).click();
    assert.equal(await password.inputValue(), 'replacement-secret_456');
    await testButton(page).click();
    assert.equal(await password.isDisabled(), true);
    assert.deepEqual(await page.evaluate(() => ({ kind: calls[0][0].kind, password: calls[0][0].password, useSaved: calls[0][2] })),
      { kind, password: 'replacement-secret_456', useSaved: false });
    await page.evaluate(() => pending[0].resolve({ ok: false, message: 'fixture authentication rejected' }));
    await page.waitForFunction(() => !document.querySelector('.dialog').hasAttribute('aria-busy'));
    assert.equal(await password.inputValue(), 'replacement-secret_456');
    await page.getByRole('button', { name: '保存', exact: true }).click();
    assert.equal(await page.evaluate(() => saves[0].password), 'replacement-secret_456');
  }));

  test(`${kind} retains saved ciphertext until password is explicitly replaced`, () => withPage(async page => {
    await page.evaluate(kind => { dialog.close(); openForm({ ...saved, kind }); }, kind);
    const password = page.getByLabel('密码', { exact: true });
    assert.equal(await password.inputValue(), '');
    assert.match(await password.getAttribute('placeholder'), /已保存密码/);
    await testButton(page).click();
    assert.equal(await page.evaluate(() => calls[0][0].password), '');
    assert.equal(await page.evaluate(() => calls[0][2]), true);
    await page.evaluate(() => pending[0].resolve({ ok: true }));
    await page.waitForFunction(() => !document.querySelector('.dialog').hasAttribute('aria-busy'));
    await page.getByRole('button', { name: '保存', exact: true }).click();
    assert.deepEqual(await page.evaluate(() => ({ password: saves[0].password, stored: saves[0].config.password })),
      { password: undefined, stored: 'ciphertext' });
    await page.evaluate(kind => openForm({ ...saved, kind }), kind);
    await password.click(); await password.pressSequentially('new-secret');
    await password.press('ControlOrMeta+A'); await password.pressSequentially('updated-secret');
    await testButton(page).click();
    assert.equal(await page.evaluate(() => calls[1][0].password), 'updated-secret');
    assert.equal(await page.evaluate(() => calls[1][2]), false);
    await page.evaluate(() => pending[1].resolve({ ok: true }));
    await page.waitForFunction(() => !document.querySelector('.dialog').hasAttribute('aria-busy'));
    await page.getByRole('button', { name: '保存', exact: true }).click();
    assert.equal(await page.evaluate(() => saves[1].password), 'updated-secret');
    assert.equal(await page.evaluate(() => saves[1].config.password), 'ciphertext');
  }));
}

const fillPassword = page => page.getByLabel('密码', { exact: true }).fill('test-secret');

for (const kind of ['mysql', 'postgresql', 'sqlserver']) test(`empty ${kind} password requires explicit intent without IPC`, () => withPage(async page => {
  await page.evaluate(kind => { dialog.close(); openForm(null, kind); }, kind);
  await testButton(page).click();
  await assert.match(await status(page).innerText(), /请输入密码/);
  assert.equal(await page.evaluate(() => calls.length), 0);
  assert.equal(await page.getByLabel('密码', { exact: true }).getAttribute('aria-invalid'), 'true');
  assert.equal(await page.getByRole('button', { name: '保存', exact: true }).isEnabled(), true);
  await page.getByRole('checkbox', { name: '使用空密码 / 无密码认证', exact: true }).check();
  await testButton(page).click();
  assert.equal(await page.evaluate(() => calls[0][0].password), '');
  await page.evaluate(() => pending[0].resolve({ ok: false, message: 'Access denied' }));
  await page.waitForFunction(() => !document.querySelector('.dialog').hasAttribute('aria-busy'));
  assert.match(await status(page).innerText(), /Access denied/);
}));

test('editing preserves encrypted saved password; explicit clearing requires confirmation', () => withPage(async page => {
  await page.evaluate(() => { dialog.close(); openForm(saved); });
  await testButton(page).click();
  assert.equal(await page.evaluate(() => calls[0][2]), true);
  await page.evaluate(() => pending[0].resolve({ ok: true, version: '8.0' }));
  await page.waitForFunction(() => !document.querySelector('.dialog').hasAttribute('aria-busy'));
  await fillPassword(page);
  await page.getByLabel('密码', { exact: true }).fill('');
  await testButton(page).click();
  assert.equal(await page.evaluate(() => calls.length), 1);
  assert.match(await status(page).innerText(), /请输入密码/);
}));

test('blank or invalid network fields fail locally without entering busy state', () => withPage(async page => {
  await fillPassword(page);
  for (const [label, value, message] of [['主机 / 地址', ' ', /主机/], ['端口', '', /端口/], ['端口', '0', /端口/], ['端口', '1.5', /整数/], ['端口', '65536', /端口/]]) {
    await page.getByLabel('主机 / 地址', { exact: true }).fill('localhost');
    await page.getByLabel('端口', { exact: true }).fill('3306');
    await page.getByLabel(label, { exact: true }).fill(value);
    await testButton(page).click(); assert.match(await status(page).innerText(), message);
    assert.equal(await page.evaluate(() => calls.length), 0);
    assert.equal(await testButton(page).isEnabled(), true);
  }
}));

test('repeat submission is ignored, stop restores inputs, old completion cannot replace retry', () => withPage(async page => {
  await fillPassword(page); await testButton(page).click();
  await page.evaluate(() => { const b = [...dialog.footer.querySelectorAll('button')].find(b => b.textContent === '测试连接'); b.dispatchEvent(new MouseEvent('click')); });
  assert.equal(await page.evaluate(() => calls.length), 1);
  assert.equal(await page.getByLabel('密码', { exact: true }).isDisabled(), true);
  await page.getByRole('button', { name: '停止等待', exact: true }).click();
  await page.waitForFunction(() => !document.querySelector('.dialog').hasAttribute('aria-busy'));
  assert.match(await status(page).innerText(), /已停止等待/);
  assert.equal(await page.getByLabel('密码', { exact: true }).inputValue(), 'test-secret');
  await testButton(page).click();
  await page.evaluate(() => pending[1].resolve({ ok: true, version: 'NEW_RESULT' }));
  await page.waitForFunction(() => document.querySelector('[role=status]').textContent.includes('NEW_RESULT'));
  await page.evaluate(() => pending[0].resolve({ ok: false, message: 'OLD_RESULT' }));
  assert.match(await status(page).innerText(), /NEW_RESULT/);
  await page.getByLabel('主机 / 地址', { exact: true }).fill('changed-host');
  assert.match(await status(page).innerText(), /已更改.*重新测试/);
}));

test('hung IPC expires, keeps draft and permits retry; late rejection is consumed', () => withPage(async page => {
  await page.evaluate(() => { window.fastDeadline = true; });
  await fillPassword(page); await testButton(page).click();
  await page.waitForFunction(() => document.querySelector('[role=status]').textContent.includes('超时'));
  assert.equal(await testButton(page).isEnabled(), true);
  assert.equal(await page.getByLabel('密码', { exact: true }).inputValue(), 'test-secret');
  await page.evaluate(() => { window.fastDeadline = false; });
  await testButton(page).click();
  await page.evaluate(() => pending[0].reject(new Error('late old rejection')));
  assert.equal(await page.evaluate(() => document.querySelector('.dialog').getAttribute('aria-busy')), 'true');
  await page.evaluate(() => pending[1].resolve({ ok: true }));
  await page.waitForFunction(() => document.querySelector('[role=status]').textContent.includes('连接成功'));
}));

test('advanced option diagnostics cannot keep connection test busy forever', () => withPage(async page => {
  await page.evaluate(() => { dialog.close(); openForm(saved); window.fastDeadline = true; connectionUI.driverApi.options = () => new Promise(() => {}); });
  await testButton(page).click(); await page.evaluate(() => pending[0].resolve({ ok: true }));
  await page.waitForFunction(() => document.querySelector('[role=status]').textContent.includes('超时'));
  assert.equal(await testButton(page).isEnabled(), true);
}));

for (const close of ['取消', '关闭', 'Escape']) test(`closing via ${close} ignores pending completion and leaves reopened dialog intact`, () => withPage(async page => {
  await fillPassword(page); await testButton(page).click();
  assert.equal(await page.getByRole('button', { name: '停止等待', exact: true }).evaluate(el => el === document.activeElement), true);
  if (close === 'Escape') await page.keyboard.press('Escape');
  else await page.getByRole('button', { name: close, exact: true }).click();
  assert.equal(await page.locator('.dialog').count(), 0);
  assert.equal(await page.locator('#opener').evaluate(el => el === document.activeElement), true);
  await page.evaluate(() => { openForm(); pending[0].resolve({ ok: true, version: 'STALE' }); });
  assert.doesNotMatch(await status(page).innerText(), /STALE/);
  assert.equal(await testButton(page).isEnabled(), true);
}));

test('anonymous H2 is not forced to provide a password and saving does not require a test', () => withPage(async page => {
  await page.evaluate(() => { dialog.close(); openForm(null, 'h2'); });
  await testButton(page).click(); assert.equal(await page.evaluate(() => calls.length), 1);
  await page.evaluate(() => pending[0].resolve({ ok: true }));
  await page.waitForFunction(() => !document.querySelector('.dialog').hasAttribute('aria-busy'));
  await page.getByRole('button', { name: '保存', exact: true }).click();
  assert.equal(await page.evaluate(() => saves.length), 1);
}));

const fillArchery = async page => {
  await page.getByLabel('平台地址', { exact: true }).fill('https://archery.example.com:8443/prefix/');
  await page.getByLabel('LDAP 账号', { exact: true }).fill('ldap-user');
  await page.getByLabel('LDAP 密码', { exact: true }).fill('ldap-secret');
  await page.getByLabel('实例名称', { exact: true }).fill('actual-instance');
};

test('Archery dedicated fields are accessible and test/save encode the same readonly config', () => withPage(async page => {
  await page.evaluate(() => { dialog.close(); openForm(null, 'archery'); });
  assert.equal(await page.getByLabel('平台地址', { exact: true }).inputValue(), '');
  assert.equal(await page.getByLabel('查询行数', { exact: true }).inputValue(), '1000');
  for (const label of ['连接名称', '平台地址', 'LDAP 账号', '实例名称', '查询行数']) {
    assert.equal(await page.getByLabel(label, { exact: true }).getAttribute('required'), '');
  }
  assert.equal(await page.getByLabel('端口', { exact: true }).count(), 0);
  assert.equal(await page.getByLabel('附加参数', { exact: true }).count(), 0);
  assert.equal(await page.getByLabel('数据库驱动版本', { exact: true }).count(), 0);
  assert.match(await status(page).innerText(), /只读查询.*非全量.*过期需重连/);
  await fillArchery(page);
  await page.getByLabel('默认库', { exact: true }).fill('default-db');
  await page.getByLabel('查询行数', { exact: true }).fill('500');
  await testButton(page).click();
  assert.equal(await page.getByLabel('实例名称', { exact: true }).isDisabled(), true);
  const request = await page.evaluate(() => calls[0][0]);
  assert.equal(request.host, 'https://archery.example.com:8443/prefix/');
  assert.equal(request.port, 443);
  assert.equal(request.user, 'ldap-user');
  assert.equal(request.password, 'ldap-secret');
  assert.equal(request.database, 'default-db');
  assert.deepEqual(JSON.parse(request.params), { instance_name: 'actual-instance', query_limit: 500 });
  assert.doesNotMatch(request.params, /ldap-secret|password|user|session/);
  await page.evaluate(() => pending[0].resolve({ ok: true }));
  await page.waitForFunction(() => !document.querySelector('.dialog').hasAttribute('aria-busy'));
  await page.getByRole('button', { name: '保存', exact: true }).click();
  const result = await page.evaluate(() => saves[0]);
  assert.equal(result.config.params, request.params);
  assert.equal(result.config.read_only, true);
  assert.equal(result.config.keep_alive, false);
  assert.equal(result.password, 'ldap-secret');
}));

test('Archery legacy config refills and preserves encrypted password until explicit replacement/removal', () => withPage(async page => {
  await page.evaluate(() => { dialog.close(); window.archerySaved = { ...saved, kind: 'archery', host: 'https://archery.example.com/prefix/', user: 'ldap-user', params: 'instance_name=saved-instance;query_limit=10000;password=legacy-secret', read_only: false, keep_alive: true }; openForm(archerySaved); });
  assert.equal(await page.getByLabel('实例名称', { exact: true }).inputValue(), 'saved-instance');
  assert.equal(await page.getByLabel('查询行数', { exact: true }).inputValue(), '10000');
  assert.match(await page.getByLabel('LDAP 密码', { exact: true }).getAttribute('placeholder'), /留空保持不变/);
  await testButton(page).click();
  assert.equal(await page.evaluate(() => calls[0][2]), true);
  assert.doesNotMatch(await page.evaluate(() => calls[0][0].params), /legacy-secret|password/);
  await page.evaluate(() => pending[0].resolve({ ok: true }));
  await page.waitForFunction(() => !document.querySelector('.dialog').hasAttribute('aria-busy'));
  await page.getByRole('button', { name: '保存', exact: true }).click();
  assert.deepEqual(await page.evaluate(() => ({ password: saves[0].password, stored: saves[0].config.password, readOnly: saves[0].config.read_only, keepAlive: saves[0].config.keep_alive })), { password: undefined, stored: 'ciphertext', readOnly: true, keepAlive: false });
  await page.evaluate(() => openForm(archerySaved));
  await page.getByLabel('LDAP 密码', { exact: true }).fill('replacement-secret');
  await testButton(page).click();
  assert.equal(await page.evaluate(() => calls[1][2]), false);
  assert.equal(await page.evaluate(() => calls[1][0].password), 'replacement-secret');
  await page.evaluate(() => pending[1].resolve({ ok: true }));
  await page.waitForFunction(() => !document.querySelector('.dialog').hasAttribute('aria-busy'));
  await page.getByRole('button', { name: '保存', exact: true }).click();
  assert.equal(await page.evaluate(() => saves[1].password), 'replacement-secret');
  await page.evaluate(() => openForm(archerySaved));
  await page.getByRole('checkbox', { name: '保存密码（加密保存在本地）', exact: true }).uncheck();
  await page.getByRole('button', { name: '保存', exact: true }).click();
  assert.deepEqual(await page.evaluate(() => ({ password: saves[2].password, stored: saves[2].config.password })), { password: '', stored: '' });
}));

test('invalid Archery fields block both test/save and expose status-linked focused errors', () => withPage(async page => {
  await page.evaluate(() => { dialog.close(); openForm(null, 'archery'); });
  await fillArchery(page);
  for (const [label, value] of [['平台地址', 'http://localhost'], ['LDAP 账号', ' '], ['实例名称', ' '], ['查询行数', '0'], ['查询行数', '10001'], ['查询行数', '1.5']]) {
    await fillArchery(page); await page.getByLabel('查询行数', { exact: true }).fill('1000');
    const control = page.getByLabel(label, { exact: true }); await control.fill(value);
    await testButton(page).click();
    assert.equal(await control.getAttribute('aria-invalid'), 'true');
    assert.equal(await control.evaluate(el => el === document.activeElement), true);
    assert.ok((await control.getAttribute('aria-describedby')).split(' ').includes(await status(page).getAttribute('id')));
    await page.getByRole('button', { name: '保存', exact: true }).click();
    assert.equal(await page.evaluate(() => calls.length), 0);
    assert.equal(await page.evaluate(() => saves.length), 0);
  }
  await fillArchery(page); await page.getByLabel('查询行数', { exact: true }).fill('1000');
  await page.getByLabel('LDAP 密码', { exact: true }).fill('');
  await testButton(page).click(); assert.match(await status(page).innerText(), /LDAP 密码/);
  assert.equal(await page.evaluate(() => calls.length), 0);
  await page.getByRole('tab', { name: '高级', exact: true }).click();
  const help = await page.getByRole('tabpanel').filter({ visible: true }).innerText();
  assert.match(help, /max.*平台授权上限.*每次只取当前页/);
  assert.match(help, /SQL Server.*TOP.*表结构只读查看/);
  assert.match(help, /双击表可直接只读分页浏览并后台统计总数/);
  assert.match(help, /表数据编辑、写入、事务、表级及整库导出不支持/);
  assert.match(help, /查询页结果可按下载权限导出 CSV\/JSON/);
}));

test('Archery max tests, saves and refills as a canonical string with keyboard accessible input', () => withPage(async page => {
  await page.evaluate(() => { dialog.close(); openForm(null, 'archery'); });
  await fillArchery(page);
  const limit = page.getByLabel('查询行数', { exact: true });
  await limit.fill('MAX'); await testButton(page).click();
  assert.equal(JSON.parse(await page.evaluate(() => calls[0][0].params)).query_limit, 'max');
  await page.evaluate(() => pending[0].resolve({ ok: true }));
  await page.waitForFunction(() => !document.querySelector('.dialog').hasAttribute('aria-busy'));
  await page.getByRole('button', { name: '保存', exact: true }).click();
  assert.equal(JSON.parse(await page.evaluate(() => saves[0].config.params)).query_limit, 'max');
  await page.evaluate(() => openForm({ ...saved, kind: 'archery', host: 'https://archery.example.com', user: 'u', params: '{"instance_name":"i","query_limit":"max"}' }));
  assert.equal(await page.getByLabel('查询行数', { exact: true }).inputValue(), 'max');
}));
