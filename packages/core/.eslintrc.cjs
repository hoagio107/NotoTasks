module.exports = {
  extends: ['../../.eslintrc.cjs'],
  env: {
    browser: false, // Core should not use browser APIs directly without abstraction
    node: true
  },
  rules: {
    'no-restricted-imports': ['error', {
      'paths': [
        {
          'name': 'dexie',
          'message': 'CẤM import Dexie vào @notoplus/core. Hãy dùng Adapter Pattern.'
        },
        {
          'name': '@tauri-apps/api',
          'message': 'CẤM import API Tauri vào @notoplus/core.'
        },
        {
          'name': '@tauri-apps/plugin-fs',
          'message': 'CẤM import plugin-fs vào @notoplus/core.'
        },
        {
          'name': 'react-native',
          'message': 'CẤM import react-native vào @notoplus/core.'
        },
        {
          'name': 'react-dom',
          'message': 'CẤM import react-dom vào @notoplus/core.'
        }
      ]
    }]
  }
};
