import { defineConfig, loadEnv } from 'vite';

export default defineConfig(({ mode }) => {
  // Load env file based on `mode` in the current working directory.
  // By default, only env variables prefixed with `VITE_` are exposed.
  // We use loadEnv to access all env variables.
  const env = loadEnv(mode, process.cwd() + '/..', '');

  const apiPort = env.API_PORT || '8080';
  const apiTarget = `http://localhost:${apiPort}`;

  return {
    server: {
      host: '0.0.0.0',
      port: 3000,
      proxy: {
        '/api': {
          target: apiTarget,
          changeOrigin: true,
        },
        '/health': {
          target: apiTarget,
          changeOrigin: true,
        },
      },
    },
    build: {
      target: 'es2020',
      outDir: 'dist',
    },
  };
});
