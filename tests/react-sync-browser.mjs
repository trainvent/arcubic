import {chromium} from 'playwright-core';
import assert from 'node:assert/strict';
const base=process.argv[2]||'http://localhost:5173';
const browser=await chromium.launch({executablePath:'/usr/bin/google-chrome',headless:true,args:['--no-sandbox']});
try{
 const page=await browser.newPage({reducedMotion:'reduce'});
 const errors=[];
 page.on('pageerror',error=>errors.push(error.message));
 await page.goto(`${base}/tests/fixtures/react-sync.html`);
 const button=page.getByRole('button',{name:'Sync',exact:true});
 const state=()=>button.locator('svg').evaluate(svg=>({
  paused:svg.animationsPaused(),time:svg.getCurrentTime(),
  paths:svg.querySelectorAll('path').length,
  dash:getComputedStyle(svg.querySelector('path')).strokeDasharray,
  arrow:(()=>{const m=svg.querySelector('polygon').getCTM();return [m.a,m.b,m.c,m.d,m.e,m.f];})(),
 }));
 const idle=await state();
 assert.equal(idle.paused,true);assert.equal(idle.time,0);
 await page.getByRole('button',{name:'Toggle work'}).click();
 assert.equal(await button.getAttribute('aria-busy'),'true');
 assert.ok(await button.isDisabled());
 const initial=await state();
 assert.equal(initial.paths,1);assert.notEqual(initial.dash,'none');
 assert.deepEqual(initial.arrow,idle.arrow);
 await page.waitForTimeout(120);
 assert.deepEqual(await state(),initial,'reduced motion must preserve the initial tracer and arrow');
 await page.emulateMedia({reducedMotion:'no-preference'});
 await page.waitForFunction(()=>!document.querySelector('.arc-sync-trace').animationsPaused());
 await page.waitForTimeout(120);
 assert.ok((await state()).time>0);
 assert.notDeepEqual((await state()).arrow,initial.arrow);
 await page.emulateMedia({reducedMotion:'reduce'});
 await page.waitForFunction(()=>document.querySelector('.arc-sync-trace').animationsPaused());
 assert.deepEqual(await state(),initial,'changing the preference during work must reset to the initial frame');
 assert.equal(await button.getAttribute('aria-busy'),'true');
 await page.getByRole('button',{name:'Toggle work'}).click();
 assert.equal(await button.getAttribute('aria-busy'),null);
 assert.equal(await button.isDisabled(),false);
 assert.deepEqual(errors,[]);
 console.log('Refresh: initial tracer/arrow, idle/busy semantics and live motion-preference changes passed.');
}finally{await browser.close();}
