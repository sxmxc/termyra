"""Observe the accessible frame and controls emitted by the production client."""

from playwright.sync_api import expect


def ready(page):
    expect(page.locator("form")).to_have_attribute("aria-busy", "false", timeout=15000)
    expect(page.locator("pre")).not_to_contain_text("[X] Skip", timeout=30000)


def screen(page, text):
    ready(page)
    expect(page.locator("pre")).to_contain_text(text)


def button(page, label):
    return page.get_by_role("button", name=label, exact=True)


def press(page, key, *, delay_ms=0):
    page.keyboard.press(key, delay=delay_ms)
    ready(page)
