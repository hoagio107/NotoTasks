import { MathBlock } from './MathBlock';
import { ChartBlock } from './ChartBlock';
import { WhiteboardBlock } from './WhiteboardBlock';
import { MermaidBlock } from './MermaidBlock';
import { QRBlock } from './QRBlock';
import { BarcodeBlock } from './BarcodeBlock';
import { CardBlock } from './CardBlock';

export const appCustomBlocks = {
  math: MathBlock(),
  chart: ChartBlock(),
  whiteboard: WhiteboardBlock(),
  mermaid: MermaidBlock(),
  qr: QRBlock(),
  barcode: BarcodeBlock(),
  card: CardBlock(),
};
