export interface MermaidTemplateItem {
  label: string;
  icon: string;
  code: string;
}

export const MERMAID_TEMPLATES: MermaidTemplateItem[] = [
  {
    label: 'Flowchart',
    icon: '⬡',
    code: `flowchart TD
    A[Start] --> B{Condition?}
    B -- Yes --> C[Do Something]
    B -- No --> D[Do Other]
    C --> E[End]
    D --> E`,
  },
  {
    label: 'Sequence',
    icon: '↔',
    code: `sequenceDiagram
    Alice->>Bob: Hello Bob!
    Bob-->>Alice: Hi Alice!
    Alice->>Bob: How are you?
    Bob-->>Alice: Great, thanks!`,
  },
  {
    label: 'Class',
    icon: '□',
    code: `classDiagram
    class Animal {
      +String name
      +makeSound() void
    }
    class Dog {
      +fetch() void
    }
    Animal <|-- Dog`,
  },
  {
    label: 'ER Diagram',
    icon: '⊞',
    code: `erDiagram
    CUSTOMER ||--o{ ORDER : places
    ORDER ||--|{ ITEM : contains
    CUSTOMER {
      string name
      string email
    }
    ORDER {
      int id
      date created
    }`,
  },
  {
    label: 'Gantt',
    icon: '▦',
    code: `gantt
    title Project Plan
    dateFormat YYYY-MM-DD
    section Phase 1
      Research    :a1, 2024-01-01, 7d
      Design      :a2, after a1, 5d
    section Phase 2
      Development :a3, after a2, 14d
      Testing     :a4, after a3, 5d`,
  },
  {
    label: 'Mindmap',
    icon: '✦',
    code: `mindmap
  root((Project))
    Research
      Competitors
      Users
    Design
      Wireframes
      Mockups
    Development
      Frontend
      Backend`,
  },
  {
    label: 'Pie Chart',
    icon: '◔',
    code: `pie title Budget
    "Frontend" : 30
    "Backend" : 25
    "Design" : 20
    "Testing" : 15
    "DevOps" : 10`,
  },
  {
    label: 'Timeline',
    icon: '──',
    code: `timeline
    title History of AI
    1950 : Alan Turing proposes Turing Test
    1956 : Term "Artificial Intelligence" coined
    1997 : Deep Blue beats Kasparov
    2012 : Deep Learning breakthrough
    2022 : ChatGPT released`,
  },
];
