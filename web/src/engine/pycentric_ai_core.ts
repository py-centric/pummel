// Zero-SDK local AI adapter for PyCentric.
// Replaces the prohibited Google GenAI SDK in React 19 web SPAs (ADR-L1-UI-01).
// Talks to a local Ollama instance over plain HTTP fetch. When no local AI
// endpoint is configured it degrades to an explicit offline/unconfigured
// fallback instead of calling any remote model API.
import type { FoundItem, MissingReport } from './lostAndFound';
import {
  validateGeminiMatchCandidates,
  type GeminiMatchSuggestion,
} from './lostAndFound';

export interface AiMatchAnalysisInput {
  foundItems: FoundItem[];
  missingReports: MissingReport[];
}

export interface AiMatchAnalysisResult {
  matches: GeminiMatchSuggestion[];
  model: string;
  analyzedAtIso: string;
  offline: boolean;
}

const DEFAULT_OLLAMA_BASE_URL = 'http://localhost:11434';
const DEFAULT_OLLAMA_MODEL = 'gemma3:4b';
const OLLAMA_REQUEST_TIMEOUT_MS = 30_000;

export function getOllamaBaseUrl(): string {
  return process.env.OLLAMA_BASE_URL ?? DEFAULT_OLLAMA_BASE_URL;
}

/** True only when an explicit local AI endpoint has been configured. */
export function isOllamaConfigured(): boolean {
  return Boolean(process.env.OLLAMA_BASE_URL);
}

function buildMatchPrompt(foundItems: FoundItem[], missingReports: MissingReport[]): string {
  const foundSummaryText = foundItems
    .map(
      (f) =>
        `- [FOUND id="${f.id}"] Title: "${f.title}" | Category: ${f.category} | Location: ${f.locationFound} | Description: ${f.description} | Logged: ${f.foundAtIso}`
    )
    .join('\n');

  const missingSummaryText = missingReports
    .map(
      (m) =>
        `- [MISSING id="${m.id}"] Item: "${m.itemName}" | Category: ${m.category} | Reporter (${m.reporterType}): ${m.reporterName} | Last Seen: ${m.lastSeenLocation} | Description: ${m.description} | Lost: ${m.lostAtIso}`
    )
    .join('\n');

  return [
    'Analyze the following campus/school Facilities Found Items and Missing Item Reports.',
    'Compare text descriptions, locations, categories, distinctive markings, and any attached photos.',
    'Return plausible match candidates ordered by confidencePct (0-100). Only return pairs with genuine similarity (confidencePct >= 35).',
    '',
    'OPEN FOUND ITEMS:',
    foundSummaryText,
    '',
    'ACTIVE MISSING REPORTS:',
    missingSummaryText,
  ].join('\n');
}

export async function runOllamaMatchAnalysis(
  input: AiMatchAnalysisInput
): Promise<AiMatchAnalysisResult> {
  const { foundItems, missingReports } = input;
  const nowIso = new Date().toISOString();

  // Explicit offline / unconfigured fallback: no local AI endpoint set.
  if (!isOllamaConfigured()) {
    return {
      matches: [],
      model: 'offline',
      analyzedAtIso: nowIso,
      offline: true,
    };
  }

  const baseUrl = getOllamaBaseUrl().replace(/\/+$/, '');
  const model = process.env.OLLAMA_MODEL ?? DEFAULT_OLLAMA_MODEL;
  const prompt = buildMatchPrompt(foundItems, missingReports);

  try {
    const response = await fetch(`${baseUrl}/api/chat`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        model,
        messages: [{ role: 'user', content: prompt }],
        stream: false,
        format: 'json',
      }),
      signal: AbortSignal.timeout(OLLAMA_REQUEST_TIMEOUT_MS),
    });

    if (!response.ok) {
      throw new Error(`Ollama returned HTTP ${response.status}`);
    }

    const data = (await response.json()) as {
      message?: { content?: string };
    };
    const rawText = (data?.message?.content ?? '').trim();

    let parsedCandidates: unknown = [];
    try {
      parsedCandidates = JSON.parse(rawText);
    } catch {
      parsedCandidates = [];
    }

    const validFoundIds = new Set(foundItems.map((f) => f.id));
    const validMissingIds = new Set(missingReports.map((m) => m.id));
    const matches = validateGeminiMatchCandidates(
      parsedCandidates,
      validFoundIds,
      validMissingIds,
      nowIso
    );

    return { matches, model, analyzedAtIso: nowIso, offline: false };
  } catch (err) {
    const message = err instanceof Error ? err.message : 'Ollama request failed';
    console.error('[pycentric_ai_core] Ollama error:', message);
    return {
      matches: [],
      model,
      analyzedAtIso: nowIso,
      offline: true,
    };
  }
}
