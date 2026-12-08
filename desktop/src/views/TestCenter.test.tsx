import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import TestCenter from "./TestCenter";
import { api } from "../lib/tauri";

vi.mock("../lib/tauri", () => ({
  api: {
    getFailedConnections: vi.fn(),
    clearFailedConnections: vi.fn(),
    getPassthroughDomains: vi.fn(),
    addPassthroughDomain: vi.fn(),
    removePassthroughDomain: vi.fn(),
    probeTarget: vi.fn(),
    autoDiscoverProfile: vi.fn(),
    getStatus: vi.fn(),
    startEngine: vi.fn(),
    stopEngine: vi.fn(),
    addSite: vi.fn(),
  },
  onBlockcheckProgress: vi.fn(() => Promise.resolve(() => {})),
}));

vi.mock("../lib/i18n", () => ({
  useI18n: () => ({ lang: "tr", t: (key: string) => key }),
}));

beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(api.getFailedConnections).mockResolvedValue([
    {
      domain: "broken-bank.example",
      stage: "TLS_HANDSHAKE",
      reason: "Connection reset after ClientHello split",
      timestamp_epoch_secs: 1790000000,
      auto_exempted: false,
      hit_count: 3,
    },
  ]);
  vi.mocked(api.getPassthroughDomains).mockResolvedValue(["already-exempt.example"]);
  vi.mocked(api.addPassthroughDomain).mockResolvedValue(undefined);
});

afterEach(cleanup);

it("renders failed sites from tunnel ring buffer and exempts on click", async () => {
  const pushLog = vi.fn();
  render(<TestCenter pushLog={pushLog} />);

  expect(await screen.findByText("broken-bank.example")).toBeTruthy();
  expect(screen.getByText("TLS_HANDSHAKE")).toBeTruthy();
  expect(screen.getByText("x3")).toBeTruthy();
  expect(screen.getByText("already-exempt.example")).toBeTruthy();

  const btn = screen.getByRole("button", { name: "test_failures_exempt_btn" });
  fireEvent.click(btn);

  await waitFor(() => {
    expect(api.addPassthroughDomain).toHaveBeenCalledWith("broken-bank.example");
  });
  expect(await screen.findByText("test_failures_auto_exempted")).toBeTruthy();
});
