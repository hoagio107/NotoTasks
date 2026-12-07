export const WELCOME_NOTE_BLOCKS = [
  {
    id: 'block-1',
    type: 'heading',
    props: { textColor: 'default', backgroundColor: 'default', textAlignment: 'left', level: 1 },
    content: [{ type: 'text', text: '👋 Welcome to NotoPlus!', styles: {} }],
    children: [],
  },
  {
    id: 'block-2',
    type: 'paragraph',
    props: { textColor: 'default', backgroundColor: 'default', textAlignment: 'left' },
    content: [
      { type: 'text', text: 'Are you ready to build your ', styles: {} },
      { type: 'text', text: 'Second Brain', styles: { bold: true, textColor: 'blue' } },
      { type: 'text', text: '?', styles: {} },
    ],
    children: [],
  },
  {
    id: 'block-3',
    type: 'heading',
    props: { textColor: 'default', backgroundColor: 'default', textAlignment: 'left', level: 3 },
    content: [{ type: 'text', text: '🚀 How to get started?', styles: {} }],
    children: [],
  },
  {
    id: 'block-4',
    type: 'bulletListItem',
    props: { textColor: 'default', backgroundColor: 'default', textAlignment: 'left' },
    content: [
      { type: 'text', text: 'Type ', styles: {} },
      { type: 'text', text: '/', styles: { bold: true, code: true } },
      {
        type: 'text',
        text: ' to open the block insertion menu (Heading, Checklist, Table...).',
        styles: {},
      },
    ],
    children: [],
  },
  {
    id: 'block-5',
    type: 'bulletListItem',
    props: { textColor: 'default', backgroundColor: 'default', textAlignment: 'left' },
    content: [
      { type: 'text', text: 'Drag and drop the ', styles: {} },
      { type: 'text', text: '⋮⋮', styles: { bold: true } },
      { type: 'text', text: ' icon at the beginning of any line to move content blocks.', styles: {} },
    ],
    children: [],
  },
  {
    id: 'block-6',
    type: 'bulletListItem',
    props: { textColor: 'default', backgroundColor: 'default', textAlignment: 'left' },
    content: [
      { type: 'text', text: 'Select any text to reveal the quick formatting menu.', styles: {} },
    ],
    children: [],
  },
  {
    id: 'block-7',
    type: 'checkListItem',
    props: {
      textColor: 'default',
      backgroundColor: 'default',
      textAlignment: 'left',
      checked: false,
    },
    content: [
      { type: 'text', text: "Check this box when you're ready to explore!", styles: {} },
    ],
    children: [],
  },
];
