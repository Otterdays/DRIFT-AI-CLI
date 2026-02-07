/**
 * DriftWire - TCP streaming server for renderer communication
 */

import { LLMClient } from "./llm.ts";

const PORT = 9999;
const API_KEY = Deno.env.get("OPENROUTER_API_KEY") || "";

interface WireMessage {
    type: "token" | "tool" | "status";
    payload: string;
    seq: number;
}

let sequence = 0;
let llm: LLMClient | null = null;

if (API_KEY) {
    llm = new LLMClient(API_KEY);
    console.log("[Wire] LLM client initialized");
} else {
    console.log("[Wire] No OPENROUTER_API_KEY - running in mock mode");
}

function createMessage(type: WireMessage["type"], payload: string): string {
    const msg: WireMessage = { type, payload, seq: sequence++ };
    return JSON.stringify(msg) + "\n";
}

async function streamLLMResponse(conn: Deno.Conn, encoder: TextEncoder, prompt: string) {
    if (!llm) return;

    await conn.write(encoder.encode(createMessage("status", "Thinking...")));

    await llm.streamChat(
        [{ role: "user", content: prompt }],
        {
            onToken: async (token) => {
                try {
                    await conn.write(encoder.encode(createMessage("token", token)));
                } catch { /* connection closed */ }
            },
            onDone: async () => {
                try {
                    await conn.write(encoder.encode(createMessage("status", "Done")));
                } catch { /* connection closed */ }
            },
            onError: async (err) => {
                try {
                    await conn.write(encoder.encode(createMessage("status", `Error: ${err}`)));
                } catch { /* connection closed */ }
            },
        }
    );
}

async function handleConnection(conn: Deno.Conn) {
    console.log("[Wire] Renderer connected");
    const encoder = new TextEncoder();

    const mode = llm ? "LLM Ready" : "Mock Mode";
    await conn.write(encoder.encode(createMessage("status", mode)));

    if (!llm) {
        // Mock mode
        const mockResponse = "Hello! I'm Drift Agent (mock mode). Set OPENROUTER_API_KEY to enable real AI.";
        for (const char of mockResponse) {
            try {
                await conn.write(encoder.encode(createMessage("token", char)));
                await new Promise(r => setTimeout(r, 30));
            } catch { break; }
        }
        await conn.write(encoder.encode(createMessage("status", "Done")));
    } else {
        // Real LLM greeting
        await streamLLMResponse(conn, encoder, "You are Drift, a helpful AI coding assistant in a terminal. Briefly introduce yourself in one sentence.");
    }

    conn.close();
}

export async function startWireServer() {
    const listener = Deno.listen({ port: PORT });
    console.log(`[Wire] Listening on port ${PORT}`);

    for await (const conn of listener) {
        handleConnection(conn);
    }
}
