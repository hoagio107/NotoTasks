import React from 'react';

export function SortIcon({ className, ...props }: React.SVGProps<SVGSVGElement>) {
  return (
    <svg 
      width="24" height="24" viewBox="0 0 24 24" 
      fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" strokeMiterlimit="1.5"
      className={className} 
      {...props}
    >
      <path d="M5,3l0,18" />
      <path d="M2,18l3,3l3,-3" />
      <path d="M10,3l12,0" />
      <path d="M10,9l10,0" />
      <path d="M10,15l8,0" />
      <path d="M10,21l6,0" />
    </svg>
  );
}
