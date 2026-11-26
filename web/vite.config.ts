import tailwind from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [react(), tailwind()],
  build: {
    assetsDir: 'ui-assets',
    rollupOptions: {
      output: {
        entryFileNames: 'ui-assets/app.js',
        assetFileNames: 'ui-assets/app.[ext]',
      },
    },
  },
});
