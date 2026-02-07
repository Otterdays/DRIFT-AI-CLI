/**
 * Drift Agent Host - Deno TypeScript runtime
 * Handles LLM orchestration, tool execution, context management
 */

import { startWireServer } from "./wire.ts";

interface AgentConfig {
  llmProvider: "openai" | "anthropic" | "openrouter" | "local";
  modelId: string;
}

const config: AgentConfig = {
  llmProvider: "openrouter",
  modelId: "anthropic/claude-3.5-sonnet",
};

async function main() {
  console.log("[Drift Agent] Starting...");
  console.log(`[Drift Agent] Provider: ${config.llmProvider}`);
  console.log(`[Drift Agent] Model: ${config.modelId}`);

  // Start wire server for renderer communication
  await startWireServer();
}

main();
