// 生产查询结果向导 + Chrome；mock只控制文件任务回执，不写数据库或真实用户文件。
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile, mkdir } from 'node:fs/promises';
import { build } from 'esbuild';
import { chromium } from 'playwright-core';

const built = await build({ stdin: { contents: 'export { openResultExportDialog } from "./src/dialogs/ImportExportDialog.ts";', resolveDir: process.cwd(), loader: 'ts' }, bundle: true, write: false, platform: 'browser', format: 'iife', globalName: 'QueryExport', logLevel: 'silent' });
test('查询结果导出窗口仅CSV/JSON，明示重查、有界批量、真实进度与取消', { timeout: 60000 }, async () => {
  const browser = await chromium.launch({ executablePath: process.env.BROWSER_EXE || 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true });
  try {
    const page = await browser.newPage({ viewport: { width: 1100, height: 850 } }); page.setDefaultTimeout(10000);
    const errors = []; page.on('pageerror', error => errors.push(error.message));
    await page.route('http://localhost/**', route => route.fulfill({ contentType: 'text/html', body: '<!doctype html><button id="entry">导出结果</button>' }));
    await page.goto('http://localhost/'); await page.addStyleTag({ content: await readFile('src/styles/base.css', 'utf8') }); await page.addScriptTag({ content: built.outputFiles[0].text });
    await page.evaluate(() => {
      window.calls = []; window.waiters = []; window.cancelAttempts = 0;
      window.__PREVIEW_MOCK__ = {
        transfer_task_progress: () => ({ status: 'running', processed: 1234, total: 0, message: '已写入1234行，文件12000000字节' }),
        cancel_transfer_task: args => {
          calls.push(['cancel', args]);
          if (++cancelAttempts === 1) throw new Error('任务尚未启动');
          waiters.at(-1)?.reject(new Error('任务已取消，未发布文件'));
        },
      };
      window.openFixture = archery => {
        window.dialog?.close();
        window.dialog = QueryExport.openResultExportDialog({ id: 'conn', kind: archery ? 'archery' : 'sqlite', name: 'fixture' }, opts => {
          calls.push(['export', opts]); return new Promise((resolve, reject) => waiters.push({ resolve, reject }));
        }, archery ? '按原查询重新执行，各批不构成一致性快照' : '读取已完成的结果缓存', { requery: archery, pageSize: 10 });
      };
      openFixture(true);
    });
    const dialog = page.getByRole('dialog', { name: '导出结果' });
    const formats = dialog.locator('select').first();
    assert.deepEqual(await formats.locator('option').evaluateAll(options => options.map(option => option.value)), ['csv', 'json']);
    assert.match(await dialog.innerText(), /按原查询重新执行/);
    await dialog.getByRole('combobox', { name: '导出每批行数' }).selectOption('50');
    await dialog.getByRole('textbox', { name: '导出最多行数' }).fill('3000');
    await dialog.getByRole('button', { name: '下一步' }).click();
    const file = dialog.locator('input[type="text"]').filter({ visible: true }).last(); await file.fill('C:\\fixture\\result.csv');
    await dialog.getByRole('button', { name: '开始导出', exact: true }).click();
    await page.waitForFunction(() => calls.some(call => call[0] === 'export'));
    const opts = await page.evaluate(() => calls.find(call => call[0] === 'export')[1]);
    assert.equal(opts.format, 'csv'); assert.equal(opts.query_page_size, 50); assert.equal(opts.limit, 3000); assert.match(opts.query_task_id, /^query_export_/);
    await page.waitForFunction(() => document.body.textContent.includes('1234'));
    assert.equal(await dialog.getByRole('progressbar').getAttribute('aria-valuenow'), null);
    await mkdir('.tmp/archery-query-export', { recursive: true }); await page.screenshot({ path: '.tmp/archery-query-export/progress.png' });
    await dialog.getByRole('button', { name: '取消导出', exact: true }).click();
    await page.waitForFunction(() => calls.some(call => call[0] === 'cancel'));
    await page.waitForFunction(() => document.body.textContent.includes('未发布文件'));
    assert.equal(await page.evaluate(() => calls.filter(call => call[0] === 'export').length), 1);
    assert.equal(await page.evaluate(() => calls.filter(call => call[0] === 'cancel').length), 2);
    assert.equal(await dialog.getByRole('button', { name: '开始导出', exact: true }).isEnabled(), true);
    await page.evaluate(() => openFixture(false));
    assert.deepEqual(await page.getByRole('dialog').locator('select').first().locator('option').evaluateAll(options => options.map(option => option.value)), ['csv', 'json', 'sql']);
    assert.deepEqual(errors, []);
  } finally { await browser.close(); }
});
