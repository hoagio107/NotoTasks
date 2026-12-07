import DOMPurify from 'dompurify';

const SCRIPT_TAG_REGEX = /<script[\s\S]*?>[\s\S]*?<\/script>|<script[^>]*\/>/gi;
const EVENT_HANDLER_ATTR_REGEX = /\son[a-z]+\s*=\s*(?:"[^"]*"|'[^']*'|[^\s>]+)/gi;
const JAVASCRIPT_PROTOCOL_REGEX = /javascript\s*:/gi;

export function sanitizeSvgMarkup(rawSvg: string): string {
  const trimmed = rawSvg.trim();
  if (!trimmed.toLowerCase().startsWith('<svg') || !trimmed.toLowerCase().endsWith('</svg>')) {
    return '';
  }

  const stripped = trimmed
    .replace(SCRIPT_TAG_REGEX, '')
    .replace(EVENT_HANDLER_ATTR_REGEX, '')
    .replace(JAVASCRIPT_PROTOCOL_REGEX, '');

  const purified = DOMPurify.sanitize(stripped, {
    USE_PROFILES: { svg: true, svgFilters: true },
  }).trim();

  if (!purified.toLowerCase().startsWith('<svg')) {
    return '';
  }
  return purified;
}
