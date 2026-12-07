import { useEffect, useState } from 'react';
import { Folder } from 'lucide-react';

const ASCII_NAME_RE = /^[a-z0-9_-]+$/i;
const IMAGE_URL_RE = /^(https?:\/\/|data:image\/|blob:)/i;

interface ProjectIconBadgeProps {
  icon?: string;
  color?: string;
  sizeClass?: string;
}

export function ProjectIconBadge({
  icon,
  color = '#3b82f6',
  sizeClass = 'w-4 h-4',
}: ProjectIconBadgeProps) {
  const [hasImageError, setHasImageError] = useState(false);
  const trimmed = icon?.trim() ?? '';

  useEffect(() => {
    setHasImageError(false);
  }, [trimmed]);

  if (!trimmed || ASCII_NAME_RE.test(trimmed) || hasImageError) {
    return (
      <span
        className={`${sizeClass} inline-flex items-center justify-center shrink-0`}
        style={{ color }}
      >
        <Folder className="w-full h-full" />
      </span>
    );
  }

  if (trimmed.startsWith('<svg')) {
    return (
      <span
        className={`${sizeClass} inline-flex items-center justify-center shrink-0`}
        style={{ color }}
        dangerouslySetInnerHTML={{ __html: trimmed }}
      />
    );
  }

  if (IMAGE_URL_RE.test(trimmed)) {
    return (
      <img
        src={trimmed}
        alt=""
        className={`${sizeClass} object-contain shrink-0`}
        onError={() => setHasImageError(true)}
      />
    );
  }

  return (
    <span className={`${sizeClass} inline-flex items-center justify-center shrink-0 text-sm leading-none`}>
      {trimmed}
    </span>
  );
}
