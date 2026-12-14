import http from "k6/http";
import { check, sleep } from "k6";

const BASE_URL = (__ENV.BASE_URL || "http://127.0.0.1:3000").replace(/\/$/, "");
const COUNTRY = __ENV.COUNTRY || "WORLD";
const FILTER = __ENV.FILTER || "trending";
const QUERY = __ENV.QUERY || "rust video";
const PROFILE_ID = __ENV.PROFILE_ID || "";
const COOKIE = __ENV.COOKIE || "";
const HEADERS = COOKIE ? { Cookie: COOKIE } : {};

export const options = {
  vus: Number(__ENV.VUS || 10),
  duration: __ENV.DURATION || "30s",
};

export default function () {
  const profileQuery = PROFILE_ID ? `&profileId=${encodeURIComponent(PROFILE_ID)}` : "";
  const feed = http.get(
    `${BASE_URL}/api/feed?filter=${encodeURIComponent(FILTER)}&country=${encodeURIComponent(COUNTRY)}${profileQuery}`,
    { headers: HEADERS, tags: { workload: "feed" } },
  );
  check(feed, {
    "feed responds with HTTP 200": (response) => response.status === 200,
  });

  const search = http.post(
    `${BASE_URL}/api/search`,
    JSON.stringify({ q: QUERY, country: COUNTRY, ...(PROFILE_ID ? { profileId: PROFILE_ID } : {}) }),
    {
      headers: { ...HEADERS, "Content-Type": "application/json" },
      tags: { workload: "search" },
    },
  );
  check(search, {
    "search responds with HTTP 200": (response) => response.status === 200,
  });

  sleep(1);
}
