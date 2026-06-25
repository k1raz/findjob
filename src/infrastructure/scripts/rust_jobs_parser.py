from __future__ import annotations

import argparse
from datetime import date, datetime, timedelta
from typing import Optional

from playwright.sync_api import sync_playwright

URL = "https://rustjobs.dev/"
USER_AGENT = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/122.0.0.0 Safari/537.36"


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description="Parse RustJobs.dev vacancies with salary, location and application links."
    )
    parser.add_argument(
        "--days",
        type=int,
        default=30,
        help="How many days back to include. Default: 30.",
    )
    parser.add_argument(
        "--headful",
        action="store_true",
        help="Run browser in headed mode.",
    )
    return parser


def inject_stealth(page):
    stealth_script = """
    Object.defineProperty(navigator, 'webdriver', { get: () => false });
    const getParameter = WebGLRenderingContext.prototype.getParameter;
    WebGLRenderingContext.prototype.getParameter = function(parameter) {
        if (parameter === 37445) return 'Google Inc. (NVIDIA)';
        if (parameter === 37446) return 'ANGLE (NVIDIA GeForce RTX 3080 Direct3D11 vs_5_0 ps_5_0)';
        return getParameter.apply(this, arguments);
    };
    window.chrome = { runtime: {} };
    const originalToString = Function.prototype.toString;
    Function.prototype.toString = function() {
        if (this === Function.prototype.toString) return originalToString.call(originalToString);
        return originalToString.call(this);
    };
    """
    page.add_init_script(stealth_script)


def text_or_none(locator) -> Optional[str]:
    try:
        if locator.count() == 0: return None
        return locator.first.inner_text().strip() or None
    except Exception:
        return None


def attr_or_none(locator, attr: str) -> Optional[str]:
    try:
        if locator.count() == 0: return None
        return locator.first.get_attribute(attr) or None
    except Exception:
        return None


def close_popup(page) -> None:
    try:
        close_btn = page.locator("button:has-text('Close'), button:has-text('Dismiss')").first
        if close_btn.count() > 0 and close_btn.is_visible(timeout=500):
            close_btn.click(timeout=1000)
    except Exception:
        pass


def parse_posted_date(raw_text: Optional[str], raw_datetime: Optional[str]) -> Optional[date]:
    today = date.today()
    lowered = (raw_text or "").strip().lower()
    if "today" in lowered: return today
    if "yesterday" in lowered: return today - timedelta(days=1)
    if "days ago" in lowered:
        try:
            days = int(lowered.split()[0])
            return today - timedelta(days=days)
        except Exception:
            pass

    if raw_datetime:
        clean_dt = raw_datetime.strip().split('T')[0]
        try:
            return datetime.strptime(clean_dt, "%Y-%m-%d").date()
        except ValueError:
            parts = clean_dt.split('-')
            if len(parts) == 3:
                try:
                    return date(int(parts[0]), int(parts[1]), int(parts[2]))
                except ValueError:
                    pass
    return None


def extract_jobs(page) -> list[dict]:
    jobs = []
    cards = page.locator("li article")
    count = cards.count()
    for idx in range(count):
        card = cards.nth(idx)
        title = text_or_none(card.locator("h2"))
        if not title: continue

        company = text_or_none(card.locator("div.text-sm.font-medium").first) or "Unknown"

        job_type = text_or_none(card.locator("div.flex.items-center.gap-x-1").nth(0))

        salary = None
        location = None

        badges = card.locator("div.flex.items-center.gap-x-1")
        for b_idx in range(badges.count()):
            badge_text = text_or_none(badges.nth(b_idx))
            if not badge_text: continue

            if "$" in badge_text or "€" in badge_text or "£" in badge_text:
                salary = badge_text
            elif any(country_char in badge_text for country_char in "🌍📍") or len(badge_text) > 3:
                if badge_text not in [job_type, salary]:
                    location = badge_text

        time_locator = card.locator("time")
        posted_date = parse_posted_date(text_or_none(time_locator), attr_or_none(time_locator, "datetime"))

        job_url = attr_or_none(card.locator("a").first, "href")
        if job_url and job_url.startswith("/"):
            job_url = f"https://rustjobs.dev{job_url}"

        apply_el = card.locator("a", has_text="Apply Now").first
        apply_url = attr_or_none(apply_el, "href")
        if apply_url and apply_url.startswith("/"):
            apply_url = f"https://rustjobs.dev{apply_url}"

        jobs.append({
            "title": title,
            "company": company,
            "job_type": job_type,
            "salary": salary,
            "location": location,
            "posted_date": posted_date,
            "posted_text": text_or_none(time_locator),
            "job_url": job_url,
            "apply_url": apply_url,
        })
    return jobs


def resolve_application_target(browser, url: str) -> str:
    if not url: return "No link"
    if url.startswith("mailto:"): return url

    context = browser.new_context(user_agent=USER_AGENT)
    page = context.new_page()
    inject_stealth(page)

    final_target = url
    try:
        page.goto(url, wait_until="commit", timeout=10000)
        page.wait_for_timeout(1500)
        final_target = page.url
    except Exception:
        pass
    finally:
        context.close()
    return final_target


import json


def parse_jobs_json(url: str = URL, days: int = 30, proxy: str = None) -> str:
    if not url:
        url = URL

    print(f"DEBUG: Starting parse_jobs_json for {url}")
    cutoff = date.today() - timedelta(days=days)

    with sync_playwright() as playwright:
        print("DEBUG: Playwright started")
        browser_args = ["--disable-blink-features=AutomationControlled", "--no-sandbox"]
        if proxy:
            print(f"DEBUG: Using proxy {proxy}")
            browser_args.append(f"--proxy-server={proxy}")

        try:
            browser = playwright.chromium.launch(
                headless=True,
                args=browser_args
            )
            print("DEBUG: Browser launched")
            context = browser.new_context(user_agent=USER_AGENT)
            page = context.new_page()
            inject_stealth(page)

            print(f"DEBUG: Navigating to {url}")
            page.goto(url, wait_until="domcontentloaded", timeout=60000)

            # Ждем любой контент, который похож на список
            print("DEBUG: Waiting for job cards")
            page.wait_for_selector("li article, div article, .job-card", timeout=15000)
            print("DEBUG: Job cards found")
        except Exception as e:
            content = page.content()[:500]
            print(f"DEBUG ERROR: {str(e)}")
            print(f"DEBUG: Page title: {page.title()}. Content preview: {content}")
            return json.dumps([])

        close_popup(page)

        for _ in range(5):
            jobs = extract_jobs(page)
            if any(j["posted_date"] and j["posted_date"] < cutoff for j in jobs):
                break

            btn = page.get_by_role("button", name="Load more jobs")
            if btn.count() > 0 and btn.is_visible():
                btn.click()
                page.wait_for_timeout(2000)
                close_popup(page)
            else:
                break

        all_jobs = extract_jobs(page)
        filtered_jobs = []
        for j in all_jobs:
            if j["posted_date"] and j["posted_date"] >= cutoff:
                apply_url = j.get("apply_url") or j.get("job_url")
                apply_email = None
                if apply_url and apply_url.startswith("mailto:"):
                    apply_email = apply_url.replace("mailto:", "").split("?")[0]
                    apply_url = None

                filtered_jobs.append({
                    "id": 0,
                    "title": j.get("title") or "N/A",
                    "company": j.get("company") or "N/A",
                    "position": j.get("job_type") or "N/A",
                    "salary": j.get("salary") or "N/A",
                    "location": j.get("location") or "N/A",
                    "posted_date": j["posted_date"].isoformat(),
                    "apply_url": apply_url,
                    "apply_email": apply_email,
                    "apply_linkedin": None,
                    "source": "RustJobs",
                })

        browser.close()
        return json.dumps(filtered_jobs)


def main() -> None:
    args = build_parser().parse_args()
    cutoff = date.today() - timedelta(days=args.days)

    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(
            headless=not args.headful,
            args=["--disable-blink-features=AutomationControlled", "--no-sandbox"]
        )
        context = browser.new_context(user_agent=USER_AGENT)
        page = context.new_page()
        inject_stealth(page)

        print(f"Loading {URL}...")
        try:
            page.goto(URL, wait_until="domcontentloaded", timeout=60000)
            page.wait_for_selector("li article", timeout=15000)
        except Exception as e:
            print(f"Warning: Could not find job articles: {e}")
            page.screenshot(path="debug_error.png")

        close_popup(page)

        # Подгружаем вакансии
        for i in range(10):
            jobs = extract_jobs(page)
            if any(j["posted_date"] and j["posted_date"] < cutoff for j in jobs):
                break

            btn = page.get_by_role("button", name="Load more jobs")
            if btn.count() > 0 and btn.is_visible():
                btn.click()
                page.wait_for_timeout(2000)
                close_popup(page)
            else:
                break

        all_jobs = extract_jobs(page)
        filtered_jobs = [j for j in all_jobs if j["posted_date"] and j["posted_date"] >= cutoff]

        if not filtered_jobs:
            print(f"No jobs found since {cutoff}.")
            return

        print(f"\nFound {len(filtered_jobs)} jobs. Resolving application targets...\n")

        for idx, job in enumerate(filtered_jobs, start=1):
            print(f"{idx}. {job['title']} @ {job['company']}")
            print(f"   Type: {job['job_type'] or 'N/A'} | Location: {job['location'] or 'N/A'}")
            print(f"   Salary: {job['salary'] or 'Not specified'}")
            print(f"   Posted: {job['posted_text']} ({job['posted_date']})")
            print(f"   Job URL: {job['job_url'] or 'N/A'}")

            # Резолвим финальную ссылку
            target = resolve_application_target(browser, job['apply_url'])
            print(f"   Apply to: {target}")
            print("-" * 40)

        browser.close()


if __name__ == "__main__":
    main()
