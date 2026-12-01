// 已构建的真实查询页面；显式模拟平台，不代表真实Archery/SQL Server验收。
import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { chromium } from 'playwright-core';
const root = process.cwd();
const browser = await chromium.launch({ executablePath: process.env.BROWSER_EXE || 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true });
const page = await browser.newPage({ viewport: { width: 1500, height: 900 } });
page.setDefaultTimeout(10000);
const errors = []; page.on('pageerror', error => errors.push(error.message));
try {
  const html = (await fs.readFile(path.join(root, 'dist/index.html'), 'utf8')).replace('<head>', '<head><script src="/preview-bootstrap.js"></script>');
  let bootstrap = await fs.readFile(path.join(root, 'public/preview-bootstrap.js'), 'utf8');
  bootstrap = bootstrap.slice(0, bootstrap.indexOf('// 自动演示：')) + '\n} catch (e) { console.error(e); }';
  await page.addInitScript(() => {
    let mock;
    Object.defineProperty(window, '__PREVIEW_MOCK__', { configurable: true, get: () => mock, set: value => {
      mock = value; mock['plugin:event|listen'] = () => 1; mock['plugin:event|unlisten'] = () => null;
    } });
  });
  await page.route('http://localhost/**', async route => {
    const url = new URL(route.request().url());
    if (url.pathname === '/') return route.fulfill({ contentType: 'text/html', body: html });
    if (url.pathname === '/preview-bootstrap.js') return route.fulfill({ contentType: 'text/javascript', body: bootstrap });
    const file = path.join(root, 'dist', url.pathname);
    try { await route.fulfill({ contentType: file.endsWith('.css') ? 'text/css' : 'text/javascript', body: await fs.readFile(file) }); }
    catch { await route.fulfill({ status: 404, body: '' }); }
  });
  await page.goto('http://localhost/'); await page.waitForFunction(() => !!window.__APP__);
  await page.evaluate(async () => {
    const app = window.__APP__, mock = window.__PREVIEW_MOCK__;
    app.connections.find(connection => connection.id === 'c1').kind = 'archery';
    window.pageCalls = []; window.refuse = true;
    mock.execution_capabilities = () => ({ protocol: 'archery-session', read_only: true, cancel: { level: 'unsupported', reason: 'fixture' } });
    mock.completion_data = () => ({ __tables__: ['[dbo].[Items]'], __schemas__: ['dbo'], '[dbo].[Items]': ['ID'] });
    mock.plan_query_pagination = args => {
      pageCalls.push(['plan', args]);
      return { mode: 'page', sql: `SELECT [ID] FROM [dbo].[Items] ORDER BY [ID] OFFSET ${args.offset} ROWS FETCH NEXT ${args.limit} ROWS ONLY`, limit: args.limit, empty: false };
    };
    mock.query_result_snapshot = () => { throw new Error('fixture只读'); };
    mock.execute_sql = args => {
      pageCalls.push(['sql', args]);
      if (refuse) throw new Error('Archery 单次响应超过 8 MiB 上限；请减少每页条数');
      const [, offset, size] = args.sql.match(/OFFSET (\d+) ROWS FETCH NEXT (\d+)/);
      const rows = Array.from({ length: Math.min(Number(size), Math.max(0, 25 - Number(offset))) }, (_, i) => [String(Number(offset) + i + 1)]);
      return { elapsed_ms: 20, messages: [], sets: [{ columns: [{ name: 'ID', data_type: 'int' }], rows, total: rows.length, affected: 0, message: '' }] };
    };
    mock.execute_sql_v2 = args => {
      const request = args.request;
      try { return { execution_id: request.execution_id, state: 'succeeded', result: mock.execute_sql({ sql: request.sql }), error: null }; }
      catch (error) { return { execution_id: request.execution_id, state: 'failed', result: null, error: { code: 'ARCHERY_RESPONSE_LIMIT', message: error.message, retryable: false } }; }
    };
    await app.openQueryTab('c1', 'SELECT [ID] FROM [dbo].[Items] ORDER BY [ID]', 'navkit');
  });
  const size = page.getByRole('combobox', { name: 'Archery 每次查询行数', exact: true });
  await size.waitFor({ state: 'visible' }); await size.selectOption('10');
  assert.equal(await page.evaluate(() => pageCalls.filter(call => call[0] === 'sql').length), 0);
  await page.evaluate(() => window.__APP__.activeView().executeSelection(false));
  await page.waitForFunction(() => !window.__APP__.activeView().resultBusy());
  assert.equal(await size.isEnabled(), true); assert.equal(await size.inputValue(), '10');
  await size.selectOption('1');
  assert.equal(await page.evaluate(() => pageCalls.filter(call => call[0] === 'sql').length), 1);
  await page.evaluate(async () => { refuse = false; await window.__APP__.activeView().executeSelection(false); });
  await page.waitForFunction(() => !window.__APP__.activeView().resultBusy());
  assert.equal(await page.evaluate(() => window.__APP__.activeView().serverPage.limit), 1);
  await page.evaluate(() => window.__APP__.activeView().loadResultPage('next'));
  assert.equal(await page.evaluate(() => window.__APP__.activeView().resultPages.page(0).offset), 1);
  const before = await page.evaluate(() => pageCalls.filter(call => call[0] === 'sql').length);
  await page.evaluate(() => window.__APP__.activeView().loadResultPage('previous'));
  assert.equal(await page.evaluate(() => pageCalls.filter(call => call[0] === 'sql').length), before);
  assert.equal(await size.inputValue(), '1');
  // 从真实查询页按钮打开生产向导，验证编辑器后来修改不会替换执行时SQL。
  await page.evaluate(() => {
    const app = window.__APP__, mock = window.__PREVIEW_MOCK__;
    window.exportOrigin = app.activeView().serverPage.sql;
    mock.export_query_requery = args => { pageCalls.push(['export-query', args]); return 12; };
    app.activeView().editor.setSql('SELECT [Name] FROM [dbo].[OtherItems] ORDER BY [Name]');
  });
  await page.locator('.tab-toolbar').getByRole('button', { name: '导出结果', exact: true }).click();
  const exportDialog = page.getByRole('dialog', { name: '导出结果' });
  assert.match(await exportDialog.innerText(), /重新查询/);
  await exportDialog.getByRole('combobox', { name: '导出每批行数' }).selectOption('10');
  await exportDialog.getByRole('textbox', { name: '导出最多行数' }).fill('12');
  await exportDialog.getByRole('button', { name: '下一步', exact: true }).click();
  await exportDialog.locator('input[type="text"]').filter({ visible: true }).last().fill('C:\\fixture\\query.csv');
  await exportDialog.getByRole('button', { name: '开始导出', exact: true }).click();
  await page.waitForFunction(() => document.body.textContent.includes('导出完成，共 12 行'));
  const exported = await page.evaluate(() => ({ origin: exportOrigin, args: pageCalls.find(call => call[0] === 'export-query')[1], tab: window.__APP__.activeTab }));
  assert.equal(exported.args.sql, exported.origin);
  assert.equal(exported.args.opts.connection_id, 'c1');
  assert.equal(exported.args.opts.schema, 'navkit');
  assert.equal(exported.args.namespace, 'navkit');
  assert.equal(exported.args.ownerId, exported.tab.id);
  assert.equal(exported.args.opts.limit, 12);
  assert.equal(exported.args.pageSize, 10);
  assert.match(exported.args.taskId, /^query_export_/);
  assert.equal(await page.evaluate(() => pageCalls.filter(call => call[0] === 'sql').length), before);
  await fs.mkdir('.tmp/archery-query-export', { recursive: true });
  await page.screenshot({ path: '.tmp/archery-query-export/query-entry.png' });
  await exportDialog.locator('button').filter({ hasText: /^关闭$/ }).click();
  await page.evaluate(async () => {
    window.__PREVIEW_MOCK__.get_archery_table_metadata = () => ({ database: 'navkit', schema: 'Sales', table: 'Order.Items', columns: [{ name: 'ID', primary_key: true }, { name: 'Name', primary_key: false }] });
    await window.__APP__.openTableTab('c1', 'navkit', '[Sales].[Order.Items]', 'table');
  });
  const opened = await page.evaluate(() => ({ sql: window.__APP__.activeView().editor.getSql(), tab: window.__APP__.activeTab, plans: pageCalls.filter(call => call[0] === 'plan') }));
  assert.equal(opened.sql, 'SELECT [ID], [Name] FROM [Sales].[Order.Items] ORDER BY [ID];');
  assert.equal(opened.plans.at(-1)[1].sql, opened.sql);
  assert.equal(opened.tab.kind, 'query');
  const openedCount = await page.evaluate(() => pageCalls.filter(call => call[0] === 'sql').length);
  await page.evaluate(() => window.__APP__.openTableTab('c1', 'navkit', '[Sales].[Order.Items]', 'table'));
  assert.equal(await page.evaluate(() => pageCalls.filter(call => call[0] === 'sql').length), openedCount);
  await fs.mkdir('.tmp/archery-page2', { recursive: true });
  await page.screenshot({ path: '.tmp/archery-page2/query-page.png' });
  assert.deepEqual(errors, []);
  console.log('真实Chrome：执行前小页选择、超限零重放、手动缩页、服务器下一页、缓存上一页、查询页导出原SQL与批量参数及打开表查询通过');
} finally { await browser.close(); }
