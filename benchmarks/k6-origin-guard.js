import http from "k6/http";
import { check, sleep } from "k6";

export const options = {
  stages: [
    { duration: "10s", target: 30 },
    { duration: "20s", target: 120 },
    { duration: "10s", target: 0 },
  ],
  thresholds: {
    http_req_duration: ["p(95)<25", "p(99)<60"],
  },
};

const BASE_URL = __ENV.BASE_URL || "http://localhost:8080";
const ORIGIN_SECRET = __ENV.ORIGIN_VERIFY_SECRET || "dev-secret";

export default function () {
  const bypass = http.get(`${BASE_URL}/api/v1/origin/status`);
  check(bypass, { "bypass blocked 403": (r) => r.status === 403 });

  const allowed = http.get(`${BASE_URL}/api/v1/origin/status`, {
    headers: { "X-Origin-Verify": ORIGIN_SECRET, "CloudFront-Viewer-Country": "US" },
  });
  check(allowed, { "verified or throttled": (r) => r.status === 200 || r.status === 429 });

  sleep(0.05);
}
