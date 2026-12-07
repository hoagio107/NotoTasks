import React from 'react';

type AppImageProps = React.ImgHTMLAttributes<HTMLImageElement>;

export function AppImage(props: AppImageProps) {
  return <img alt="" {...props} />;
}
