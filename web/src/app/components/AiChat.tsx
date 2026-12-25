import { useI18n } from '../../shared/i18n';
import { useState, useRef, useEffect } from 'react';
import { api } from '../../shared/api';
import { notify } from '../../shared/toast';
import type { AmirChatResponse, AmirPlan } from '../../shared/types';
import { useAppStore } from '../store/appStore';
import { applyAmirPlan } from '../../shared/aiPlan';
import { AiPlanPreview, type AiPlanState } from './AiPlanPreview';
import { IcoClose } from './Icons';

type ChatMessage = {
  id: string;
  role: 'user' | 'assistant';
  content: string;
  plan?: AmirPlan;
  planState?: AiPlanState;
  planError?: string | null;
};

export function AiChat({ onExecuted }: { onExecuted: () => void }) {
  const { t } = useI18n();
  const selectedIds = useAppStore((s) => s.selectedIds);
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [input, setInput] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [showAiChat, setShowAiChat] = useState(false);
  const [sessionId, setSessionId] = useState<string | null>(null);
  const [applyingId, setApplyingId] = useState<string | null>(null);
  const messagesEndRef = useRef<HTMLDivElement>(null);
  const inputRef = useRef<HTMLTextAreaElement>(null);

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [messages]);

  async function send() {
    const text = input.trim();
    if (!text || loading) return;
    setError(null);

    const userMsg: ChatMessage = {
      id: `user-${Date.now()}`,
      role: 'user',
      content: text,
    };
    setMessages(prev => [...prev, userMsg]);
    setInput('');
    setLoading(true);

    try {
      const response: AmirChatResponse = await api.amirChat({
        session_id: sessionId,
        text,
        selected_ids: selectedIds.length ? selectedIds : null,
      });

      if (!sessionId) {
        setSessionId(response.session_id);
      }

      const assistantMsg: ChatMessage = {
        id: `assistant-${Date.now()}`,
        role: 'assistant',
        content: response.reply || response.summary,
        plan: response.plan,
        planState: response.plan ? 'pending' : undefined,
        planError: null,
      };
      setMessages(prev => [...prev, assistantMsg]);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }

    setLoading(false);
  }

  async function applyPlan(msgId: string, plan: AmirPlan) {
    if (applyingId) return;
    setApplyingId(msgId);
    try {
      const outcome = await applyAmirPlan(plan);
      for (const warning of outcome.warnings.slice(0, 3)) {
        notify.warning(warning);
      }
      if (outcome.success) {
        setMessages(prev => prev.map(msg =>
          msg.id === msgId ? { ...msg, planState: 'applied', planError: null } : msg,
        ));
      } else {
        setMessages(prev => prev.map(msg =>
          msg.id === msgId
            ? { ...msg, planState: 'error', planError: outcome.error ?? 'Unknown error' }
            : msg,
        ));
      }
      if (outcome.appliedCount > 0) onExecuted();
    } catch (err) {
      setMessages(prev => prev.map(msg =>
        msg.id === msgId
          ? { ...msg, planState: 'error', planError: err instanceof Error ? err.message : String(err) }
          : msg,
      ));
    } finally {
      setApplyingId(null);
    }
  }

  function discardPlan(msgId: string) {
    setMessages(prev => prev.map(msg =>
      msg.id === msgId && msg.planState === 'pending'
        ? { ...msg, planState: 'discarded' }
        : msg,
    ));
  }

  function handleKeyDown(e: React.KeyboardEvent) {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      send();
    }
    if (e.key === 'Escape') {
      setShowAiChat(false);
    }
  }

  function newConversation() {
    setMessages([]);
    setSessionId(null);
    setError(null);
    setApplyingId(null);
  }

  return (
    <div className="aichat-container">
      {showAiChat && (
        <div className="aichat-panel">
          <div className="aichat-header">
            <span>{t('ai.chat.assistant_title')}</span>
            <div className="aichat-actions">
              <button onClick={newConversation} className="aichat-btn" title={t('ai.chat.new_conversation')}>New</button>
              <button onClick={() => setShowAiChat(false)} className="aichat-btn close" title="Close">&times;</button>
            </div>
          </div>

          <div className="aichat-body">
            {messages.length === 0 && !error && (
              <div className="aichat-empty">
                Ask AMIR to help with your model.
                <div className="aichat-hints">
                  <button className="hint-chip" onClick={() => setInput('create a wall')}>Create a wall</button>
                  <button className="hint-chip" onClick={() => setInput('create a column')}>Create a column</button>
                  <button className="hint-chip" onClick={() => setInput('undo')}>Undo</button>
                  <button className="hint-chip" onClick={() => setInput('how many objects do I have?')}>Query model</button>
                </div>
              </div>
            )}

            {messages.map(msg => (
              <div key={msg.id} className={`aichat-message ${msg.role}`}>
                <div className="aichat-avatar">{msg.role === 'user' ? 'You' : 'AI'}</div>
                <div className="aichat-bubble">
                  <div className="aichat-content">{msg.content}</div>
                  {msg.plan && (
                    <AiPlanPreview
                      plan={msg.plan}
                      state={msg.planState ?? 'pending'}
                      error={msg.planError}
                      applying={applyingId === msg.id}
                      onApply={() => applyPlan(msg.id, msg.plan!)}
                      onDiscard={() => discardPlan(msg.id)}
                    />
                  )}
                </div>
              </div>
            ))}

            {loading && (
              <div className="aichat-message assistant">
                <div className="aichat-avatar">AI</div>
                <div className="aichat-bubble">
                  <div className="aichat-loading">
                    <span className="aichat-dot" />
                    <span className="aichat-dot" />
                    <span className="aichat-dot" />
                  </div>
                </div>
              </div>
            )}

            {error && <div className="aichat-error">{error}</div>}
            <div ref={messagesEndRef} />
          </div>

          <div className="aichat-input-row">
            <textarea
              ref={inputRef}
              className="aichat-input"
              value={input}
              onChange={e => setInput(e.target.value)}
              onKeyDown={handleKeyDown}
              placeholder={t('ai.chat.ask_amir_something')}
              rows={2}
              disabled={loading}
            />
            <button
              className="aichat-send"
              onClick={send}
              disabled={loading || !input.trim()}
            >
              {loading ? '…' : 'Send'}
            </button>
          </div>
        </div>
      )}

      <button
        className={`aichat-toggle ${showAiChat ? 'active' : ''}`}
        onClick={() => setShowAiChat(!showAiChat)}
        title={t('ai.chat.ai_assistant')}
      >
        {showAiChat ? <IcoClose /> : 'AI'}
      </button>
    </div>
  );
}
