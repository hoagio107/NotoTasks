import React from 'react';

export function OptionIcon({ className, ...props }: React.SVGProps<SVGSVGElement>) {
  return (
    <svg 
      width="24" height="24" viewBox="0 0 24 24" 
      fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" strokeMiterlimit="1.5"
      className={className} 
      {...props}
    >
      <ellipse cx="6.028" cy="9" rx="3.028" ry="3" />
      <path d="M6,6.01l0,-4.01" />
      <path d="M6,12l0,10" />
      <ellipse cx="17.972" cy="15" rx="3.028" ry="3" />
      <path d="M18,17.99l0,4.01" />
      <path d="M18,12l0,-10" />
    </svg>
  );
}
