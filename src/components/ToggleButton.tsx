import {forwardRef,type ComponentProps} from 'react';
import {Button} from './LoadingButton';

type ToggleState = {
 pressed: boolean;
 onPressedChange: (pressed: boolean) => void;
 expanded?: never;
 onExpandedChange?: never;
 'aria-controls'?: never;
} | {
 expanded: boolean;
 onExpandedChange: (expanded: boolean) => void;
 'aria-controls': string;
 pressed?: never;
 onPressedChange?: never;
};
export type ToggleButtonProps = Omit<ComponentProps<typeof Button>,
 'asChild' | 'aria-pressed' | 'aria-expanded' | 'aria-controls'> & ToggleState;

export const ToggleButton = forwardRef<HTMLButtonElement,ToggleButtonProps>(({
 pressed,onPressedChange,expanded,onExpandedChange,'aria-controls':controls,
 className,onClick,disabled,loading,type='button',...props
},ref)=>{
 const on = expanded ?? pressed;
 return <Button {...props} ref={ref} type={type} disabled={disabled} loading={loading}
  className={['arc-toggle-button',className].filter(Boolean).join(' ')}
  data-state={on?'on':'off'}
  aria-pressed={expanded===undefined?pressed:undefined}
  aria-expanded={expanded}
  aria-controls={controls}
  onClick={event=>{
   onClick?.(event);
   if(event.defaultPrevented||disabled||loading)return;
   if(expanded===undefined)onPressedChange?.(!on);
   else onExpandedChange?.(!on);
  }}/>
});
ToggleButton.displayName='ArcubicToggleButton';
