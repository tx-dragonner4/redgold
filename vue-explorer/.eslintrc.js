module.exports = {
  root: true,
  env: {
    node: true,
    es2020: true // This enables BigInt support
  },
  extends: [
    'plugin:vue/essential',
    'eslint:recommended'
  ],
  parserOptions: {
    parser: 'babel-eslint'
  },
  rules: {
    'no-console': process.env.NODE_ENV === 'production' ? 'warn' : 'off',
    'no-debugger': process.env.NODE_ENV === 'production' ? 'warn' : 'off',
    'no-undef': 'warn', // Downgrade no-undef to warning
    'no-unused-vars': 'warn', // Downgrade unused vars to warning
    'no-extra-semi': 'warn' // Downgrade extra semicolons to warning
  },
  // Add overrides for specific files
  overrides: [
    {
      // Apply these rules to WASM-related files
      files: ['**/wasm/**/*.js', '**/components/WasmTest.vue'],
      globals: {
        BigInt: 'readonly' // Define BigInt as a global variable
      }
    }
  ]
}
