import {defineConfig} from '@playwright/test';
export default defineConfig({testDir:'tests',testMatch:'*.spec.js',workers:1,timeout:30000,
  use:{baseURL:process.env.CANON_URL??'http://127.0.0.1:8776/CANON/',headless:true,trace:'retain-on-failure',screenshot:'only-on-failure'},
  webServer:process.env.CANON_URL?undefined:{command:`python -m http.server 8776 --directory "${process.env.CANON_SITE_DIR??'../../target/identity-prototype'}" --bind 127.0.0.1`,url:'http://127.0.0.1:8776/CANON/',reuseExistingServer:false},
});
