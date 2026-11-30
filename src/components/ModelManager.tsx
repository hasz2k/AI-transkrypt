import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
    deleteModel,
    downloadModel,
    getSystemInfo,
    listLlmModels,
    listModels,
    listOllamaModels,
    ModelKind,
    OllamaModelInfo,
    SystemInfo,
    WhisperModelInfo,
} from "../lib/tauri";
import { useLanguage } from "../LanguageContext";
import { modelNotes } from "../i18n";
import { FitBadge, formatGb, SystemInfoLine } from "./ModelFit";

type Props = {
    /** "whisper" (domyślnie) lub "llm" — modele GGUF dla asystenta AI. */
    kind?: ModelKind;
    activeModelId: string;
    onSelectModel: (id: string) => void;
    onModelsChanged: (models: WhisperModelInfo[]) => void;
    onClose: () => void;
};

type ProgressPayload = {
    model_id: string;
    downloaded: number;
    total: number;
    percent: number;
};

export function ModelManager({
    kind = "whisper",
    activeModelId,
    onSelectModel,
    onModelsChanged,
    onClose,
}: Props) {
    const { t, lang } = useLanguage();
    const [models, setModels] = useState<WhisperModelInfo[]>([]);
    const [ollamaModels, setOllamaModels] = useState<OllamaModelInfo[]>([]);
    const [sys, setSys] = useState<SystemInfo | null>(null);
    const [downloadingId, setDownloadingId] = useState<string | null>(null);
    const [progress, setProgress] = useState<number>(0);
    const [error, setError] = useState<string | null>(null);

    const fetchList = kind === "llm" ? listLlmModels : listModels;
    // Whisper musi mieć zawsze co najmniej jeden model; LLM jest opcjonalny.
    const minInstalled = kind === "llm" ? 0 : 1;

    async function refresh() {
        const list = await fetchList();
        setModels(list);
        onModelsChanged(list);
    }

    useEffect(() => {
        refresh().catch((e) => setError(String(e)));
        getSystemInfo().then(setSys).catch(() => {});
        if (kind === "llm") listOllamaModels().then(setOllamaModels).catch(() => {});
    }, []);

    useEffect(() => {
        let unlisten: (() => void) | undefined;
        listen<ProgressPayload>("model-download-progress", (event) => {
            if (event.payload.model_id === downloadingId) {
                setProgress(event.payload.percent);
            }
        }).then((fn) => {
            unlisten = fn;
        });
        return () => {
            if (unlisten) unlisten();
        };
    }, [downloadingId]);

    async function handleDownload(id: string) {
        setDownloadingId(id);
        setProgress(0);
        setError(null);
        try {
            await downloadModel(id);
            await refresh();
            onSelectModel(id);
        } catch (e: any) {
            setError(e?.message ?? String(e));
        } finally {
            setDownloadingId(null);
        }
    }

    async function handleDelete(id: string) {
        setError(null);
        try {
            await deleteModel(id);
            const updated = await fetchList();
            setModels(updated);
            onModelsChanged(updated);
            if (activeModelId === id) {
                const nextInstalled = updated.find((m) => m.installed);
                if (nextInstalled) onSelectModel(nextInstalled.id);
            }
        } catch (e: any) {
            setError(e?.message ?? String(e));
        }
    }

    const installedCount = models.filter((m) => m.installed).length;

    return (
        <div
        style={{
            position: "fixed",
            inset: 0,
            background: "rgba(0, 0, 0, 0.6)",
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            zIndex: 1000,
            padding: 16,
        }}
        >
        <div
        style={{
            background: "var(--bg-card, #18181b)",
            border: "1px solid var(--border, #27272a)",
            borderRadius: 12,
            padding: 24,
            width: "100%",
            maxWidth: 620,
            maxHeight: "90vh",
            overflowY: "auto",
            display: "flex",
            flexDirection: "column",
            gap: 14,
        }}
        >
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
        <h2 style={{ margin: 0, fontSize: 18 }}>{t(kind === "llm" ? "llmModelsModalTitle" : "modelsModalTitle")}</h2>
        <button className="btn" onClick={onClose} disabled={downloadingId !== null}>
        {t("modelsClose")}
        </button>
        </div>

        <SystemInfoLine info={sys} />

        {error && <div className="error">⚠ {error}</div>}

        <div style={{ display: "flex", flexDirection: "column", gap: 10 }}>
        {models.map((m) => {
            const isActive = m.installed && m.id === activeModelId;
            const isDownloading = downloadingId === m.id;
            return (
                <div
                key={m.id}
                style={{
                    display: "flex",
                    alignItems: "center",
                    justifyContent: "space-between",
                    padding: "10px 12px",
                    borderRadius: 8,
                    border: "1px solid var(--border, #27272a)",
                    gap: 12,
                }}
                >
                <div>
                <div style={{ fontWeight: 600 }}>
                {m.name}{" "}
                <span style={{ fontSize: 12, color: "var(--text-dim)" }}>
                ({m.installed && m.installed_size_mb ? `${m.installed_size_mb} MB` : `~${m.approx_size_mb} MB`})
                </span>
                </div>
                {modelNotes[lang][m.id] && (
                    <div style={{ fontSize: 12, color: "var(--text-dim)" }}>{modelNotes[lang][m.id]}</div>
                )}
                <div style={{ fontSize: 12, color: "var(--text-dim)", display: "flex", gap: 8, flexWrap: "wrap" }}>
                <span>{t("setupNeeds")} {formatGb(m.memory_gb)}</span>
                <FitBadge fit={m.fit} />
                </div>
                </div>

                <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                {isDownloading ? (
                    <span style={{ fontSize: 12 }}>{progress}%</span>
                ) : m.installed ? (
                    <>
                    {isActive ? (
                        <span style={{ fontSize: 12, color: "var(--success)", fontWeight: 600 }}>
                        ✓ {t("modelsActive")}
                        </span>
                    ) : (
                        <button className="btn" onClick={() => onSelectModel(m.id)}>
                        {t("modelsUse")}
                        </button>
                    )}
                    {installedCount > minInstalled && (
                        <button
                        className="btn btn--danger"
                        disabled={downloadingId !== null}
                        onClick={() => handleDelete(m.id)}
                        >
                        {t("modelsDelete")}
                        </button>
                    )}
                    </>
                ) : (
                    <button
                    className="btn btn--primary"
                    disabled={downloadingId !== null}
                    onClick={() => handleDownload(m.id)}
                    >
                    {t("modelDownload")}
                    </button>
                )}
                </div>
                </div>
            );
        })}
        </div>

        {kind === "llm" && ollamaModels.length > 0 && (
            <div style={{ display: "flex", flexDirection: "column", gap: 10 }}>
            <div style={{ fontSize: 12, color: "var(--text-dim)" }}>{t("setupOllamaGroup")}</div>
            {ollamaModels.map((m) => (
                <div
                key={m.id}
                style={{
                    display: "flex",
                    alignItems: "center",
                    justifyContent: "space-between",
                    padding: "10px 12px",
                    borderRadius: 8,
                    border: "1px solid var(--border, #27272a)",
                    gap: 12,
                }}
                >
                <div>
                <div style={{ fontWeight: 600 }}>
                {m.name}{" "}
                <span style={{ fontSize: 12, color: "var(--text-dim)" }}>({formatGb(m.size_gb)})</span>
                </div>
                <div style={{ fontSize: 12, color: "var(--text-dim)", display: "flex", gap: 8, flexWrap: "wrap" }}>
                <span>{t("setupNeeds")} {formatGb(m.memory_gb)}</span>
                <FitBadge fit={m.fit} />
                </div>
                </div>
                {m.id === activeModelId ? (
                    <span style={{ fontSize: 12, color: "var(--success)", fontWeight: 600 }}>
                    ✓ {t("modelsActive")}
                    </span>
                ) : (
                    <button className="btn" onClick={() => onSelectModel(m.id)}>
                    {t("modelsUse")}
                    </button>
                )}
                </div>
            ))}
            </div>
        )}
        </div>
        </div>
    );
}
