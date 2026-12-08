import {defineConfig} from '@playwright/test';
export default defineConfig({testDir:'tests',testMatch:'*.spec.js',workers:1,timeout:30000,
  use:{baseURL:process.env.GENES_URL??'http://127.0.0.1:8784/GENES/',headless:true,trace:'retain-on-failure',screenshot:'only-on-failure'},
  webServer:process.env.GENES_URL?undefined:{command:`python -m http.server 8784 --directory "${process.env.GENES_SITE_DIR??'../../target/kinship-prototype'}" --bind 127.0.0.1`,url:'http://127.0.0.1:8784/GENES/',reuseExistingServer:false},
});
