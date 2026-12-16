import React, { useState } from "react";
import { Trash2, X, Shield, Cpu, Zap, KeyRound, LogOut } from "lucide-react";
import type { GameConfig } from "../types";

interface GameModalProps {
  initial: GameConfig | null;
  hasSavedPassword: boolean;
  existingGames: GameConfig[];
  onSave: (game: GameConfig, newPassword: string | null) => void;
  onClearSession?: (gameId: string) => void;
  onDelete?: (gameId: string) => void;
  onClose: () => void;
}

function getHostname(raw: string): string | null {
  try {
    const u = raw.startsWith("http://") || raw.startsWith("https://") ? raw : `https://${raw}`;
    return new URL(u).hostname.toLowerCase();
  } catch {
    return null;
  }
}

const COLORS = [
  "#10b981",
  "#38bdf8",
  "#8b5cf6",
  "#f59e0b",
  "#f43f5e",
  "#ec4899",
  "#14b8a6",
  "#eab308",
];

function slugify(name: string): string {
  const base = name
    .toLowerCase()
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
  return `${base || "game"}-${Math.random().toString(36).slice(2, 6)}`;
}

export const GameModal: React.FC<GameModalProps> = ({
  initial,
  hasSavedPassword,
  existingGames,
  onSave,
  onClearSession,
  onDelete,
  onClose,
}) => {
  const isEdit = Boolean(initial);

  const [name, setName] = useState(initial?.name ?? "");
  const [url, setUrl] = useState(initial?.url ?? "https://");
  const [color, setColor] = useState(initial?.color ?? COLORS[0]);
  const [savedEmail, setSavedEmail] = useState(initial?.saved_email ?? "");
  const [passwordInput, setPasswordInput] = useState("");
  const [clearSavedPassword, setClearSavedPassword] = useState(false);
  const [autoFillLogin, setAutoFillLogin] = useState(initial?.auto_fill_login ?? true);
  const [autoSubmitLogin, setAutoSubmitLogin] = useState(initial?.auto_submit_login ?? false);
  const [sessionCleared, setSessionCleared] = useState(false);
  const [muted, setMuted] = useState(initial?.muted ?? false);
  const [ecoMode, setEcoMode] = useState(initial?.eco_mode ?? true);
  const [ecoFps, setEcoFps] = useState(initial?.eco_fps ?? 5);
  const [pauseAnimations, setPauseAnimations] = useState(initial?.pause_animations ?? true);
  const [keepAliveSpoof, setKeepAliveSpoof] = useState(initial?.keep_alive_spoof ?? true);
  const [adBlock, setAdBlock] = useState(initial?.ad_block ?? true);
  const [blockMedia, setBlockMedia] = useState(initial?.block_media ?? false);
  const [autoHibernate, setAutoHibernate] = useState(initial?.auto_hibernate_when_hidden ?? false);
  const [pulseMins, setPulseMins] = useState(initial?.pulse_interval_mins ?? 0);
  const [isolatedProfile, setIsolatedProfile] = useState(initial?.isolated_profile ?? false);
  const [userToggledIsolated, setUserToggledIsolated] = useState(false);
  const [zoom, setZoom] = useState(initial?.zoom ?? 1.0);
  const [error, setError] = useState<string | null>(null);

  const currentHost = getHostname(url);
  const duplicateHostGame = currentHost
    ? existingGames.find(
        (g) => g.id !== initial?.id && getHostname(g.url) === currentHost
      )
    : undefined;

  const handleUrlChange = (nextUrl: string) => {
    setUrl(nextUrl);
    if (!userToggledIsolated) {
      const nextHost = getHostname(nextUrl);
      const hasDup =
        nextHost &&
        existingGames.some(
          (g) => g.id !== initial?.id && getHostname(g.url) === nextHost
        );
      if (hasDup) {
        setIsolatedProfile(true);
      }
    }
  };

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const cleanName = name.trim();
    let cleanUrl = url.trim();
    if (!cleanName) {
      setError("Informe um nome para o jogo.");
      return;
    }
    if (!cleanUrl.startsWith("http://") && !cleanUrl.startsWith("https://")) {
      cleanUrl = `https://${cleanUrl}`;
    }
    try {
      new URL(cleanUrl);
    } catch {
      setError("Informe uma URL válida (ex: https://pokeidle.games).");
      return;
    }

    const passwordUpdate: string | null = clearSavedPassword
      ? ""
      : passwordInput.length > 0
      ? passwordInput
      : null;

    onSave(
      {
        id: initial?.id ?? slugify(cleanName),
        name: cleanName,
        url: cleanUrl,
        color,
        muted,
        eco_mode: ecoMode,
        eco_fps: ecoFps,
        pause_animations: pauseAnimations,
        keep_alive_spoof: keepAliveSpoof,
        ad_block: adBlock,
        block_media: blockMedia,
        auto_hibernate_when_hidden: autoHibernate,
        pulse_interval_mins: pulseMins,
        isolated_profile: isolatedProfile,
        zoom,
        saved_email: savedEmail.trim(),
        saved_password_enc: "",
        auto_fill_login: autoFillLogin,
        auto_submit_login: autoSubmitLogin,
      },
      passwordUpdate
    );
  };

  return (
    <div className="fixed inset-0 z-50 bg-black/75 backdrop-blur-sm flex items-center justify-center p-4">
      <div className="w-full max-w-xl bg-zinc-900 border border-zinc-800 rounded-2xl shadow-2xl overflow-hidden flex flex-col max-h-[90vh]">
        {/* Header */}
        <div className="px-5 py-3.5 border-b border-zinc-800 flex items-center justify-between">
          <h3 className="text-sm font-semibold text-zinc-100">
            {isEdit ? `Editar ${initial?.name}` : "Adicionar Novo Jogo Idle"}
          </h3>
          <button
            onClick={onClose}
            className="p-1 rounded-lg text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800 cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <form onSubmit={handleSubmit} className="overflow-y-auto p-5 space-y-5">
          {error && (
            <div className="p-3 rounded-lg bg-rose-500/15 border border-rose-500/30 text-rose-300 text-xs">
              {error}
            </div>
          )}

          {/* Basic Info */}
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <div>
              <label className="block text-xs font-medium text-zinc-400 mb-1">
                Nome do Jogo
              </label>
              <input
                type="text"
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="Ex: PokeDream, Huntera..."
                className="w-full px-3 py-2 rounded-lg bg-zinc-950 border border-zinc-800 focus:border-emerald-500 focus:outline-none text-sm text-zinc-100"
              />
            </div>

            <div>
              <label className="block text-xs font-medium text-zinc-400 mb-1">
                Cor de Identificação
              </label>
              <div className="flex items-center gap-1.5 h-[38px]">
                {COLORS.map((c) => (
                  <button
                    key={c}
                    type="button"
                    onClick={() => setColor(c)}
                    className={`w-6 h-6 rounded-full transition-transform cursor-pointer ${
                      color === c ? "scale-110 ring-2 ring-white ring-offset-2 ring-offset-zinc-900" : "opacity-75 hover:opacity-100"
                    }`}
                    style={{ backgroundColor: c }}
                  />
                ))}
              </div>
            </div>
          </div>

          <div>
            <label className="block text-xs font-medium text-zinc-400 mb-1">
              URL do Jogo
            </label>
            <input
              type="text"
              value={url}
              onChange={(e) => handleUrlChange(e.target.value)}
              placeholder="https://..."
              className="w-full px-3 py-2 rounded-lg bg-zinc-950 border border-zinc-800 focus:border-emerald-500 focus:outline-none text-sm text-zinc-100 font-mono"
            />
            {duplicateHostGame && (
              <p className="mt-1.5 text-[11px] text-amber-300/90 bg-amber-500/10 border border-amber-500/25 rounded-lg px-2.5 py-1.5">
                Mesmo site de <strong>{duplicateHostGame.name}</strong> detectado — deixe <strong>Sessão isolada</strong> marcada para usar outra conta sem derrubar o login!
              </p>
            )}
          </div>

          {/* Conta / Login Salvo Específico */}
          <div className="rounded-xl bg-zinc-950/80 border border-amber-500/25 p-4 space-y-3">
            <div className="flex items-center justify-between gap-2">
              <div className="flex items-center gap-2 text-xs font-semibold text-amber-300">
                <KeyRound className="w-3.5 h-3.5" />
                Login específico desta conta (salvo criptografado)
              </div>
              {isEdit && initial && onClearSession && (
                <button
                  type="button"
                  onClick={() => {
                    onClearSession(initial.id);
                    setSessionCleared(true);
                  }}
                  title="Desloga e limpa cookies apenas desta conta (não afeta as outras)"
                  className="flex items-center gap-1 px-2 py-1 rounded-md bg-zinc-900 hover:bg-zinc-800 border border-zinc-700 text-[11px] text-zinc-300 cursor-pointer"
                >
                  <LogOut className="w-3 h-3" />
                  {sessionCleared ? "Sessão limpa!" : "Trocar conta / Limpar sessão"}
                </button>
              )}
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 text-xs">
              <div>
                <label className="block text-zinc-400 mb-1">E-mail / Usuário desta conta</label>
                <input
                  type="text"
                  value={savedEmail}
                  onChange={(e) => setSavedEmail(e.target.value)}
                  placeholder="conta1@email.com"
                  className="w-full px-2.5 py-1.5 rounded-lg bg-zinc-900 border border-zinc-800 focus:border-amber-500/60 focus:outline-none text-zinc-100"
                />
              </div>

              <div>
                <div className="flex items-center justify-between mb-1">
                  <label className="text-zinc-400">Senha (DPAPI Windows)</label>
                  {hasSavedPassword && !clearSavedPassword && (
                    <button
                      type="button"
                      onClick={() => {
                        setClearSavedPassword(true);
                        setPasswordInput("");
                      }}
                      className="text-[10px] text-rose-400 hover:text-rose-300 cursor-pointer"
                    >
                      Remover senha salva
                    </button>
                  )}
                </div>
                <input
                  type="password"
                  value={passwordInput}
                  onChange={(e) => {
                    setPasswordInput(e.target.value);
                    if (e.target.value.length > 0) setClearSavedPassword(false);
                  }}
                  placeholder={
                    hasSavedPassword && !clearSavedPassword
                      ? "•••••••• (salva criptografada)"
                      : "Digite a senha para salvar"
                  }
                  className="w-full px-2.5 py-1.5 rounded-lg bg-zinc-900 border border-zinc-800 focus:border-amber-500/60 focus:outline-none text-zinc-100"
                />
              </div>

              <label className="flex items-start gap-2 cursor-pointer">
                <input
                  type="checkbox"
                  checked={autoFillLogin}
                  onChange={(e) => setAutoFillLogin(e.target.checked)}
                  className="mt-0.5 accent-amber-500"
                />
                <span>
                  <strong className="text-zinc-200 block">Preencher automaticamente</strong>
                  <span className="text-zinc-500">Preenche e-mail e senha ao abrir tela de login</span>
                </span>
              </label>

              <label className="flex items-start gap-2 cursor-pointer">
                <input
                  type="checkbox"
                  checked={autoSubmitLogin}
                  onChange={(e) => setAutoSubmitLogin(e.target.checked)}
                  className="mt-0.5 accent-amber-500"
                />
                <span>
                  <strong className="text-zinc-200 block">Clicar em Entrar sozinho</strong>
                  <span className="text-zinc-500">Faz login automático (1 vez por abertura)</span>
                </span>
              </label>
            </div>
          </div>

          {/* Eco & RAM Saving */}
          <div className="rounded-xl bg-zinc-950/80 border border-zinc-800/90 p-4 space-y-3">
            <div className="flex items-center gap-2 text-xs font-semibold text-emerald-400">
              <Zap className="w-3.5 h-3.5" />
              Economia de RAM & CPU
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 text-xs">
              <label className="flex items-start gap-2.5 cursor-pointer">
                <input
                  type="checkbox"
                  checked={ecoMode}
                  onChange={(e) => setEcoMode(e.target.checked)}
                  className="mt-0.5 accent-emerald-500"
                />
                <span>
                  <strong className="text-zinc-200 block">Modo Eco ativo</strong>
                  <span className="text-zinc-500">Limita FPS de renderização e ativa Low RAM</span>
                </span>
              </label>

              <div>
                <label className="block text-zinc-400 mb-1">Limite de FPS no Eco</label>
                <select
                  value={ecoFps}
                  onChange={(e) => setEcoFps(Number(e.target.value))}
                  disabled={!ecoMode}
                  className="w-full px-2.5 py-1.5 rounded-lg bg-zinc-900 border border-zinc-800 text-zinc-200 disabled:opacity-40"
                >
                  <option value={1}>1 FPS (Ultra Economia)</option>
                  <option value={2}>2 FPS (Muito Leve)</option>
                  <option value={5}>5 FPS (Recomendado p/ Idles)</option>
                  <option value={10}>10 FPS (Equilibrado)</option>
                  <option value={15}>15 FPS (Suave)</option>
                  <option value={30}>30 FPS (Rápido)</option>
                </select>
              </div>

              <label className="flex items-start gap-2.5 cursor-pointer">
                <input
                  type="checkbox"
                  checked={pauseAnimations}
                  onChange={(e) => setPauseAnimations(e.target.checked)}
                  className="mt-0.5 accent-emerald-500"
                />
                <span>
                  <strong className="text-zinc-200 block">Pausar animações CSS</strong>
                  <span className="text-zinc-500">Reduz repaints de GPU no Modo Eco</span>
                </span>
              </label>

              <label className="flex items-start gap-2.5 cursor-pointer">
                <input
                  type="checkbox"
                  checked={keepAliveSpoof}
                  onChange={(e) => setKeepAliveSpoof(e.target.checked)}
                  className="mt-0.5 accent-emerald-500"
                />
                <span>
                  <strong className="text-zinc-200 block">Manter ativo em 2º plano</strong>
                  <span className="text-zinc-500">Impede o jogo de pausar ao ocultar a tela</span>
                </span>
              </label>

              <label className="flex items-start gap-2.5 cursor-pointer">
                <input
                  type="checkbox"
                  checked={autoHibernate}
                  onChange={(e) => setAutoHibernate(e.target.checked)}
                  className="mt-0.5 accent-emerald-500"
                />
                <span>
                  <strong className="text-zinc-200 block">Auto-hibernar ao ocultar</strong>
                  <span className="text-zinc-500">Suspende (~0% CPU) quando sair da tela</span>
                </span>
              </label>

              <div>
                <label className="block text-zinc-400 mb-1">Modo Pulso (quando hibernado)</label>
                <select
                  value={pulseMins}
                  onChange={(e) => setPulseMins(Number(e.target.value))}
                  className="w-full px-2.5 py-1.5 rounded-lg bg-zinc-900 border border-zinc-800 text-zinc-200"
                >
                  <option value={0}>Desligado</option>
                  <option value={5}>Acordar 20s a cada 5 min</option>
                  <option value={15}>Acordar 20s a cada 15 min</option>
                  <option value={30}>Acordar 20s a cada 30 min</option>
                  <option value={60}>Acordar 20s a cada 60 min</option>
                </select>
              </div>
            </div>
          </div>

          {/* Network, Audio & Profile */}
          <div className="rounded-xl bg-zinc-950/80 border border-zinc-800/90 p-4 space-y-3">
            <div className="flex items-center gap-2 text-xs font-semibold text-sky-400">
              <Shield className="w-3.5 h-3.5" />
              Rede, Áudio, Zoom & Conta
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 text-xs">
              <label className="flex items-start gap-2.5 cursor-pointer">
                <input
                  type="checkbox"
                  checked={adBlock}
                  onChange={(e) => setAdBlock(e.target.checked)}
                  className="mt-0.5 accent-emerald-500"
                />
                <span>
                  <strong className="text-zinc-200 block">Bloquear anúncios/trackers</strong>
                  <span className="text-zinc-500">Poupa RAM e banda automaticamente</span>
                </span>
              </label>

              <label className="flex items-start gap-2.5 cursor-pointer">
                <input
                  type="checkbox"
                  checked={blockMedia}
                  onChange={(e) => setBlockMedia(e.target.checked)}
                  className="mt-0.5 accent-emerald-500"
                />
                <span>
                  <strong className="text-zinc-200 block">Bloquear vídeos/streams</strong>
                  <span className="text-zinc-500">Ultra-Eco para páginas com vídeo</span>
                </span>
              </label>

              <label className="flex items-start gap-2.5 cursor-pointer">
                <input
                  type="checkbox"
                  checked={muted}
                  onChange={(e) => setMuted(e.target.checked)}
                  className="mt-0.5 accent-emerald-500"
                />
                <span>
                  <strong className="text-zinc-200 block">Iniciar mutado</strong>
                  <span className="text-zinc-500">Silencia áudio nativo no WebView2</span>
                </span>
              </label>

              <div>
                <label className="block text-zinc-400 mb-1">
                  Zoom padrão ({Math.round(zoom * 100)}%)
                </label>
                <input
                  type="range"
                  min={0.5}
                  max={1.3}
                  step={0.05}
                  value={zoom}
                  onChange={(e) => setZoom(Number(e.target.value))}
                  className="w-full accent-emerald-500"
                />
              </div>
            </div>

            <label className="flex items-start gap-2.5 cursor-pointer pt-2 border-t border-zinc-800/80 text-xs">
              <input
                type="checkbox"
                checked={isolatedProfile}
                onChange={(e) => {
                  setUserToggledIsolated(true);
                  setIsolatedProfile(e.target.checked);
                }}
                className="mt-0.5 accent-amber-500"
              />
              <span>
                <strong className="text-zinc-200 flex items-center gap-1.5">
                  <Cpu className="w-3.5 h-3.5 text-amber-400" />
                  Sessão isolada (Multi-conta no mesmo site)
                </strong>
                <span className="text-zinc-500 block mt-0.5">
                  Usa perfil nomeado nativo do WebView2: cookies, login e sessão ficam 100% separados <strong>sem gastar RAM de outro processo</strong>. Essencial para rodar 2+ contas no mesmo jogo (ex: SigmaProject).
                </span>
              </span>
            </label>
          </div>

          {/* Actions */}
          <div className="flex items-center justify-between pt-2">
            {isEdit && onDelete && initial ? (
              <button
                type="button"
                onClick={() => onDelete(initial.id)}
                className="flex items-center gap-1.5 px-3 py-2 rounded-lg text-xs font-medium text-rose-400 hover:bg-rose-500/15 transition-colors cursor-pointer"
              >
                <Trash2 className="w-3.5 h-3.5" />
                Excluir jogo
              </button>
            ) : (
              <div />
            )}

            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={onClose}
                className="px-4 py-2 rounded-lg bg-zinc-800 hover:bg-zinc-700 text-zinc-200 text-xs font-medium transition-colors cursor-pointer"
              >
                Cancelar
              </button>
              <button
                type="submit"
                className="px-4 py-2 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-zinc-950 text-xs font-semibold transition-colors cursor-pointer"
              >
                {isEdit ? "Salvar alterações" : "Adicionar jogo"}
              </button>
            </div>
          </div>
        </form>
      </div>
    </div>
  );
};
