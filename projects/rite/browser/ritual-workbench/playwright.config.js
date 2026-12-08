import {defineConfig} from '@playwright/test';
export default defineConfig({testDir:'tests',testMatch:'*.spec.js',workers:1,timeout:30000,
  use:{baseURL:process.env.RITE_URL??'http://127.0.0.1:8785/RITE/',headless:true,trace:'retain-on-failure',screenshot:'only-on-failure'},
  webServer:process.env.RITE_URL?undefined:{command:`python -m http.server 8785 --directory "${process.env.RITE_SITE_DIR??'../../target/ritual-prototype'}" --bind 127.0.0.1`,url:'http://127.0.0.1:8785/RITE/',reuseExistingServer:false},
});
