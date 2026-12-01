// 真实 Chrome 和生产对话框；只控制读取边界，不宣称真实平台验收。
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile, mkdir } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { buildSync } from 'esbuild';
import { chromium } from 'playwright-core';
const root = new URL('../../', import.meta.url);
const bundle = buildSync({ entryPoints: [fileURLToPath(new URL('src/dialogs/ArcheryMetadataDialog.ts', root))], bundle: true,
  write: false, outdir: 'out', platform: 'browser', format: 'iife', globalName: 'metadataUI', logLevel: 'silent' });
const script = bundle.outputFiles.find(file => file.path.endsWith('.js')).text;
const css = (await readFile(new URL('src/styles/base.css', root), 'utf8')) + bundle.outputFiles.find(file => file.path.endsWith('.css')).text;
const snapshot = { database: 'SalesDb', schema: 'Sales', table: 'Order.Items', warnings: ['仅当前账号可见目录，参考 SQL 不用于完整备份。'], ddl: 'CREATE TABLE [Sales].[Order.Items] ([ID] int NOT NULL);', sections: [
  { title: '字段', sql: "SELECT TOP (2147483647) c.name FROM sys.columns c", columns: ['column_name', 'data_type', 'comment', 'default'], rows: [['ID', 'int', '<script>window.bad=1</script>', null], ['名称', 'nvarchar(40)', '中文', "(N'中文')"]] },
  { title: '索引', sql: 'SELECT TOP (2147483647) i.name FROM sys.indexes i', columns: ['index_name'], rows: [['PK_Items']] },
  { title: '外键', sql: 'SELECT TOP (2147483647) fk.name FROM sys.foreign_keys fk', columns: ['constraint_name'], rows: [] },
] };
test('SQL Server 只读结构窗口加载、错误重试、转义、键盘焦点和关闭迟到结果', async () => {
  const browser = await chromium.launch({ executablePath: process.env.BROWSER_EXE || 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true });
  try {
    const page = await browser.newPage({ viewport: { width: 1200, height: 850 } }); const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.route('http://localhost/**', route => route.fulfill({ contentType: 'text/html', body: '<!doctype html><button id="opener">查看结构</button>' }));
    await page.goto('http://localhost/'); await page.addStyleTag({ content: css }); await page.addScriptTag({ content: script });
    await page.evaluate(() => {
      window.calls=[]; window.pending=[]; window.current=true;
      window.openMetadata=()=>{ document.querySelector('#opener').focus(); window.dialog=metadataUI.openArcheryMetadataDialog('connection','SalesDb','[Sales].[Order.Items]',()=>current,(...args)=>{calls.push(args);return new Promise((resolve,reject)=>pending.push({resolve,reject}));}); };
      openMetadata();
    });
    assert.match(await page.getByRole('status').innerText(), /正在读取/);
    assert.equal(await page.getByRole('button', { name: '重新读取', exact: true }).isDisabled(), true);
    assert.deepEqual(await page.evaluate(() => calls[0]), ['connection', 'SalesDb', '[Sales].[Order.Items]']);
    await page.evaluate(() => pending[0].reject(new Error('fixture权限不足')));
    await page.waitForFunction(() => document.querySelector('[role=status]').textContent.includes('读取失败'));
    assert.match(await page.getByRole('status').innerText(), /权限不足/);
    await page.getByRole('button', { name: '重新读取', exact: true }).click();
    await page.evaluate(value => pending[1].resolve(value), snapshot);
    await page.waitForFunction(() => !document.querySelector('[role=status]').textContent.includes('正在读取'));
    assert.match(await page.getByRole('status').innerText(), /读取完成/);
    assert.equal(await page.getByRole('table').count(), 2);
    assert.equal(await page.getByText('<script>window.bad=1</script>', { exact: true }).count(), 1);
    assert.equal(await page.evaluate(() => window.bad), undefined);
    const ddl = page.getByLabel('建表参考 SQL（只读）', { exact: true });
    assert.equal(await ddl.getAttribute('readonly'), ''); assert.equal(await ddl.inputValue(), snapshot.ddl);
    assert.equal(await page.getByText('未返回可见记录', { exact: true }).count(), 1);
    await page.getByRole('button', { name: '关闭', exact: true }).focus(); await page.keyboard.press('Tab');
    assert.equal(await page.getByRole('button', { name: '关闭结构窗口', exact: true }).evaluate(el => el === document.activeElement), true);
    await page.keyboard.press('Shift+Tab');
    assert.equal(await page.getByRole('button', { name: '关闭', exact: true }).evaluate(el => el === document.activeElement), true);
    await page.getByRole('button', { name: '重新读取', exact: true }).click();
    await page.evaluate(() => pending[2].reject(new Error('fixture超时')));
    await page.waitForFunction(() => document.querySelector('[role=status]').textContent.includes('超时'));
    assert.match(await page.getByRole('status').innerText(), /上次结果保留/);
    assert.equal(await ddl.inputValue(), snapshot.ddl);
    await mkdir(new URL('.tmp/archery-max/', root), { recursive: true });
    await page.screenshot({ path: fileURLToPath(new URL('.tmp/archery-max/metadata-dialog.png', root)) });
    await page.keyboard.press('Escape'); assert.equal(await page.getByRole('dialog').count(), 0);
    assert.equal(await page.evaluate(() => document.activeElement.id), 'opener');
    await page.evaluate(() => openMetadata()); await page.keyboard.press('Escape');
    await page.evaluate(value => pending[3].resolve(value), snapshot);
    assert.equal(await page.getByRole('dialog').count(), 0);
    await page.evaluate(() => openMetadata());
    await page.evaluate(value => { current=false; pending[4].resolve(value); }, snapshot);
    await page.waitForFunction(() => document.querySelector('[role=status]').textContent.includes('上下文'));
    assert.equal(await page.getByRole('table').count(), 0);
    await page.keyboard.press('Escape'); assert.deepEqual(errors, []);
  } finally { await browser.close(); }
});
