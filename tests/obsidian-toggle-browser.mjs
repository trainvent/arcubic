import {chromium} from 'playwright-core';
import {readFileSync} from 'node:fs';
import {parseArgs} from 'node:util';
import assert from 'node:assert/strict';
import Color from 'colorjs.io';

const {values}=parseArgs({options:{'native-css':{type:'string'},'plugin-css':{type:'string'},browser:{type:'string',default:'/usr/bin/google-chrome'}}});
if(!values['native-css'])throw Error('Pass --native-css /path/to/Obsidian/app.css.');
const native=readFileSync(values['native-css'],'utf8');
const plugin=values['plugin-css']?readFileSync(values['plugin-css'],'utf8'):'';
const theme=readFileSync(new URL('../theme.css',import.meta.url),'utf8');
const fixture=readFileSync(new URL('fixtures/obsidian-toggle.html',import.meta.url),'utf8');
const browser=await chromium.launch({executablePath:values.browser,headless:true,args:['--no-sandbox']});
let contexts=0;
try {
 for(const mode of ['light','dark'])for(const order of ['before','after'])for(const motion of ['reduce','no-preference'])for(const override of [false,true]){
  const page=await browser.newPage({viewport:{width:1000,height:600}});
  await page.emulateMedia({reducedMotion:motion});
  await page.setContent(`<style>${native}</style>${order==='before'?`<style>${plugin}</style>`:''}<style>${theme}</style>${order==='after'?`<style>${plugin}</style>`:''}<style>body{padding:24px;overflow:auto}section{margin-bottom:24px}button{margin:8px}${override?'body{--arc-obs-primary-9:#663399;--arc-obs-on-primary:#ffffff}':''}</style><body class="theme-${mode}">${fixture}</body>`);
  const off=page.getByRole('button',{name:'Off',exact:true});
  const on=page.getByRole('button',{name:'On',exact:true});
  const appearance=button=>button.evaluate(e=>{
   const s=getComputedStyle(e);
   const probe=document.createElement('span');e.append(probe);
   probe.style.color='var(--arc-obs-primary-9)';const primary=getComputedStyle(probe).color;
   probe.remove();
   return {fill:s.backgroundColor,color:s.color,shadow:s.boxShadow,outline:s.outlineStyle,transform:s.transform,primary};
  });
  const initialOff=await appearance(off),initialOn=await appearance(on);
  assert.equal(initialOn.fill,initialOn.primary);
  if(motion==='reduce')assert.ok(await on.evaluate(e=>parseFloat(getComputedStyle(e).transitionDuration))<=0.001);
  assert.notEqual(initialOff.fill,initialOn.fill);
  assert.notEqual(initialOff.shadow,initialOn.shadow);
  assert.ok(Color.contrast(new Color(initialOn.color),new Color(initialOn.fill),'WCAG21')>=4.5);
  assert.notEqual((await appearance(page.getByRole('button',{name:'Ordinary selection'}))).fill,initialOn.fill);
  for(const button of [off,on]) {
   const initial=await appearance(button);
   await button.hover();assert.equal((await appearance(button)).fill,initial.fill);
   await page.mouse.down();assert.notEqual((await appearance(button)).transform,'none');
   await page.mouse.up();await page.mouse.move(0,0);
   const expected=button===off?'on':'off';
   assert.equal(await button.getAttribute('data-state'),expected);
   assert.equal(await button.getAttribute('aria-pressed'),String(expected==='on'));
   await button.focus();await page.keyboard.press('Space');
   assert.equal(await button.getAttribute('data-state'),button===off?'off':'on');
   await page.keyboard.press('Enter');await page.keyboard.press('Enter');
   assert.equal(await button.getAttribute('data-state'),button===off?'off':'on');
   assert.equal((await appearance(button)).outline,'solid');
   await button.blur();assert.equal((await appearance(button)).fill,initial.fill);
  }
  for(const state of ['off','on']){
   const disabled=page.getByRole('button',{name:`Disabled ${state}`,exact:true});
   await disabled.hover();
   await disabled.evaluate(e=>e.click());
   assert.equal(await disabled.getAttribute('data-state'),state);
   assert.equal((await appearance(disabled)).fill,state==='on'?initialOn.fill:initialOff.fill);
  }
  const properties=page.getByRole('button',{name:'Properties',exact:true});
  assert.equal((await appearance(properties)).fill,initialOn.fill);
  await properties.click();assert.equal(await properties.getAttribute('aria-expanded'),'false');
  assert.equal(await page.locator('#analytics-properties').isVisible(),false);
  await properties.focus();await page.keyboard.press('Enter');await page.mouse.move(0,0);await properties.blur();
  assert.equal(await properties.getAttribute('data-state'),'on');
  assert.equal(await properties.getAttribute('aria-expanded'),'true');
  assert.equal(await properties.getAttribute('aria-pressed'),null);
  assert.equal((await appearance(properties)).fill,initialOn.fill);
  assert.equal(await page.locator('#analytics-properties').isVisible(),true);
  contexts++;await page.close();
 }
 const fallback=await browser.newPage();
 await fallback.setContent(`<style>${native}</style><style>${plugin}</style><body class="theme-light">${fixture}</body>`);
 const button=fallback.getByRole('button',{name:'Properties',exact:true});
 const fill=await button.evaluate(e=>getComputedStyle(e).backgroundColor);
 await button.click();await button.click();
 await fallback.mouse.move(0,0);await button.blur();
 assert.equal(await button.getAttribute('aria-expanded'),'true');
 if(plugin)assert.equal(await button.evaluate(e=>getComputedStyle(e).borderTopStyle),'inset');
 assert.equal(await button.evaluate(e=>getComputedStyle(e).backgroundColor),fill);
 await fallback.close();
} finally { await browser.close(); }
console.log(`Toggle button: ${contexts} light/dark, cascade, motion and primary-override contexts passed.`);
