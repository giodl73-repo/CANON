import {defineConfig} from '@playwright/test';
export default defineConfig({testDir:'tests',testMatch:'*.spec.js',workers:1,timeout:30000,
  use:{baseURL:process.env.STORM_URL??'http://127.0.0.1:8786/STORM/',headless:true,trace:'retain-on-failure',screenshot:'only-on-failure'},
  webServer:process.env.STORM_URL?undefined:{command:`python -m http.server 8786 --directory "${process.env.STORM_SITE_DIR??'../../target/hazard-prototype'}" --bind 127.0.0.1`,url:'http://127.0.0.1:8786/STORM/',reuseExistingServer:false},
});
