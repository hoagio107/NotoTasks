import React from 'react';

export function FilterIcon({ className, ...props }: React.SVGProps<SVGSVGElement>) {
  return (
    <svg 
      width="24" height="24" viewBox="0 0 24 24" 
      fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" strokeMiterlimit="1.5"
      className={className} 
      {...props}
    >
      <path d="M2,4l20,0" />
      <path d="M5,12l14,0" />
      <path d="M8,20l8,0" />
    </svg>
  );
}
