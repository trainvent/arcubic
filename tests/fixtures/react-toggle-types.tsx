import {createRef} from 'react';
import {ToggleButton,type ToggleButtonProps} from '../../packages/react/dist/index.js';
const ref=createRef<HTMLButtonElement>();
const toggle:ToggleButtonProps={pressed:false,onPressedChange:()=>{},ref};
<ToggleButton {...toggle}>Pin</ToggleButton>;
<ToggleButton expanded={false} onExpandedChange={()=>{}} aria-controls="properties">Properties</ToggleButton>;
// @ts-expect-error A disclosure must identify its controlled region.
<ToggleButton expanded={false} onExpandedChange={()=>{}}>Properties</ToggleButton>;
// @ts-expect-error A button cannot combine action and disclosure state.
<ToggleButton pressed expanded onPressedChange={()=>{}} onExpandedChange={()=>{}} aria-controls="properties"/>;
// @ts-expect-error Controlled actions require a change callback.
<ToggleButton pressed={false}>Pin</ToggleButton>;
// @ts-expect-error ToggleButton must retain native button semantics.
<ToggleButton pressed={false} onPressedChange={()=>{}} asChild/>;
