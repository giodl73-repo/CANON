import {defineConfig} from '@playwright/test';
export default defineConfig({testDir:'tests',testMatch:'*.spec.js',workers:1,timeout:30000,
  use:{baseURL:process.env.FLORA_URL??'http://127.0.0.1:8781/FLORA/',headless:true,trace:'retain-on-failure',screenshot:'only-on-failure'},
  webServer:process.env.FLORA_URL?undefined:{command:`python -m http.server 8781 --directory "${process.env.FLORA_SITE_DIR??'../../target/plant-prototype'}" --bind 127.0.0.1`,url:'http://127.0.0.1:8781/FLORA/',reuseExistingServer:false},
});
