import React from 'react';
import type { SVGProps } from 'react';

export function MultiSelectIcon(props: SVGProps<SVGSVGElement>) {
  return (
    <svg
      width="24"
      height="24"
      viewBox="0 0 24 24"
      version="1.1"
      xmlns="http://www.w3.org/2000/svg"
      fillRule="evenodd"
      clipRule="evenodd"
      strokeLinecap="round"
      strokeLinejoin="round"
      strokeMiterlimit="1.5"
      {...props}
    >
      <path
        d="M17,6l0,-2c0,-0.53 -0.211,-1.039 -0.586,-1.414c-0.375,-0.375 -0.884,-0.586 -1.414,-0.586c-2.871,-0 -8.129,-0 -11,-0c-0.53,-0 -1.039,0.211 -1.414,0.586c-0.375,0.375 -0.586,0.884 -0.586,1.414l-0,11c-0,0.53 0.211,1.039 0.586,1.414c0.375,0.375 0.884,0.586 1.414,0.586c1,-0 2,-0 2,-0"
        fill="none"
        stroke="currentColor"
        strokeWidth="2px"
      />
      <path
        d="M9,7c-0.53,-0 -1.039,0.211 -1.414,0.586c-0.375,0.375 -0.586,0.884 -0.586,1.414l-0,11c-0,0.53 0.211,1.039 0.586,1.414c0.375,0.375 0.884,0.586 1.414,0.586l11,0c0.53,0 1.039,-0.211 1.414,-0.586c0.375,-0.375 0.586,-0.884 0.586,-1.414l0,-11c0,-0.53 -0.211,-1.039 -0.586,-1.414c-0.375,-0.375 -0.884,-0.586 -1.414,-0.586l-11,0Z"
        fill="none"
        stroke="currentColor"
        strokeWidth="2px"
      />
      <path d="M10,14l3,3.873l6,-5.873" fill="none" stroke="currentColor" strokeWidth="2px" />
    </svg>
  );
}
