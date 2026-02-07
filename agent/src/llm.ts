/**
 * LLM Client - Connects to OpenRouter for model-agnostic AI
 */

interface Message {
    role: "system" | "user" | "assistant";
    content: string;
}

interface StreamCallback {
    onToken: (token: string) => void;
    onDone: () => void;
    onError: (error: string) => void;
}

export class LLMClient {
    private apiKey: string;
    private model: string;
    private baseUrl = "https://openrouter.ai/api/v1/chat/completions";

    constructor(apiKey: string, model = "anthropic/claude-3.5-sonnet") {
        this.apiKey = apiKey;
        this.model = model;
    }

    async streamChat(messages: Message[], callback: StreamCallback): Promise<void> {
        try {
            const response = await fetch(this.baseUrl, {
                method: "POST",
                headers: {
                    "Authorization": `Bearer ${this.apiKey}`,
                    "Content-Type": "application/json",
                    "HTTP-Referer": "https://drift.sh",
                    "X-Title": "Drift AI Terminal",
                },
                body: JSON.stringify({
                    model: this.model,
                    messages,
                    stream: true,
                }),
            });

            if (!response.ok) {
                callback.onError(`API error: ${response.status}`);
                return;
            }

            const reader = response.body?.getReader();
            if (!reader) {
                callback.onError("No response body");
                return;
            }

            const decoder = new TextDecoder();
            let buffer = "";

            while (true) {
                const { done, value } = await reader.read();
                if (done) break;

                buffer += decoder.decode(value, { stream: true });
                const lines = buffer.split("\n");
                buffer = lines.pop() || "";

                for (const line of lines) {
                    if (line.startsWith("data: ")) {
                        const data = line.slice(6);
                        if (data === "[DONE]") {
                            callback.onDone();
                            return;
                        }
                        try {
                            const json = JSON.parse(data);
                            const token = json.choices?.[0]?.delta?.content;
                            if (token) {
                                callback.onToken(token);
                            }
                        } catch {
                            // Skip non-JSON lines
                        }
                    }
                }
            }
            callback.onDone();
        } catch (err) {
            callback.onError(String(err));
        }
    }
}
