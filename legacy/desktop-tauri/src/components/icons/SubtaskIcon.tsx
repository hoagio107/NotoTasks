import React from 'react';

export const SubtaskIcon = ({ className }: { className?: string }) => (
  <svg 
    className={className} 
    viewBox="0 0 6 6" 
    xmlns="http://www.w3.org/2000/svg" 
    fillRule="evenodd" 
    clipRule="evenodd" 
    strokeLinecap="round" 
    strokeLinejoin="round" 
    strokeMiterlimit="1.5"
  >
    <circle cx="1.32" cy="0.84" r="0.36" fill="none" stroke="currentColor" strokeWidth={0.48} />
    <circle cx="4.682" cy="4.92" r="0.36" fill="none" stroke="currentColor" strokeWidth={0.48} />
    <circle cx="4.684" cy="2.88" r="0.36" fill="none" stroke="currentColor" strokeWidth={0.48} />
    <path d="M4.324,4.96l-2.524,0c-0.127,0 -0.249,-0.051 -0.339,-0.141c-0.09,-0.09 -0.141,-0.212 -0.141,-0.339c0,-1.014 0,-3.28 0,-3.28" fill="none" stroke="currentColor" strokeWidth={0.48} />
    <path d="M1.32,2.88l3,0" fill="none" stroke="currentColor" strokeWidth={0.48} />
  </svg>
);
