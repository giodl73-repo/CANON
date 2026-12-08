import {defineConfig} from '@playwright/test';
export default defineConfig({testDir:'tests',testMatch:'*.spec.js',workers:1,timeout:30000,
  use:{baseURL:process.env.FAUNA_URL??'http://127.0.0.1:8778/FAUNA/',headless:true,trace:'retain-on-failure',screenshot:'only-on-failure'},
  webServer:process.env.FAUNA_URL?undefined:{command:`python -m http.server 8778 --directory "${process.env.FAUNA_SITE_DIR??'../../target/animal-prototype'}" --bind 127.0.0.1`,url:'http://127.0.0.1:8778/FAUNA/',reuseExistingServer:false},
});
