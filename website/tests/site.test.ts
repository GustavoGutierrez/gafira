import assert from 'node:assert/strict';
import { test } from 'node:test';
import { brought, formatList, motionAnswer, motionCopy, tested } from '../src/lib/capabilities.ts';
import { caseEvent, downloadEvent } from '../src/lib/analytics.ts';

test('s176_05 movement is promised only with a tested MP4', () => {
  const later = { ...tested, version: '9.0.0' };
  assert.equal(motionCopy(later, 'es'), 'Reproduce animaciones al presentar');
  assert.match(motionAnswer(later, 'en'), /still image/);
  const mp4 = { ...tested, testedExports: [...tested.testedExports, 'mp4' as const] };
  assert.equal(motionCopy(mp4, 'es'), 'Exporta en MP4');
  assert.equal(motionCopy(mp4, 'en'), 'Export as MP4');
});

test('s176_05 the formats are those tested', () => {
  assert.equal(formatList(tested, 'es'), 'PNG, JPEG, WebP, AVIF, TIFF, SVG, PDF y PowerPoint');
  assert.equal(formatList(tested, 'en'), 'PNG, JPEG, WebP, AVIF, TIFF, SVG, PDF, and PowerPoint');
});

test('s176_03 an example is counted by its name and language only', () => {
  assert.deepEqual(caseEvent({ example: 'label' }, 'es'), {
    event: 'gafira_example_file',
    example: 'label',
    site_language: 'es',
  });
  assert.equal(caseEvent({ case: 'batch' }, 'en')?.event, 'gafira_example_open');
  assert.equal(caseEvent({}, 'en'), null);
  assert.equal(downloadEvent('https://gafira.com/ejemplos/x.gaf', 'hero', 'es'), null);
});

test('s176_05 what a version brings waits until that version is tested', () => {
  assert.equal(brought({ ...tested, version: '2.6.0' }, '2.7.0'), false);
  assert.equal(brought({ ...tested, version: '2.7.0' }, '2.7.0'), true);
  assert.equal(brought({ ...tested, version: '2.10.0' }, '2.7.0'), true);
  assert.equal(brought({ ...tested, version: '3.0.0' }, '2.7.0'), true);
});
