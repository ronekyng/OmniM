import { useCallback, useEffect, useRef, useState } from 'react';
import { api } from '../../shared/api';
import type { MeshInfo, MeshMaterial } from './ThreeViewer';
import type { BomResponse, OmniObject, ObjectPropertyDef, TreeNode } from '../../shared/types';
import type { CreationForm, CreationPhase } from '../../shared/types/creation';
import { CATALOG_TYPES } from '../../shared/catalog';
import { CatalogParams } from './create/CatalogParams';
import { PropertyDefPanel } from './PropertyDefPanel';
import { IcoClose } from './Icons';
import { SkeletonLines } from './Loading';
import { useI18n } from '../../shared/i18n';
import { useDelayedLoading } from '../../shared/useDelayedLoading';

type ObjectPropertiesPanelProps = {
  selectedIds?: readonly string[];
  tree?: TreeNode[];
  meshInfo?: MeshInfo | null;
  creatingForm?: CreationForm | null;
  creationPhase?: CreationPhase;
  onSaved: () => void;
  onClose: () => void;
  onExtraChange?: (extra: { ifcClass: string; desc: string }) => void;
  onChangeForm?: (partial: Partial<CreationForm>) => void;
  onSubmitCreate?: () => void;
  panelMode?: 'floating' | 'docked';
  onToggleMode?: () => void;
  onGetMaterial?: (id: string) => MeshMaterial | undefined;
  onSetMaterial?: (id: string, mat: MeshMaterial) => void;
};

const SURFACE_TYPES = new Set(['wall', 'slab', 'roof', 'floor']);
const LINEAR_TYPES = new Set(['road', 'pipe', 'beam', 'column', 'duct', 'bridge', 'tunnel']);
const POINT_TYPES = new Set(['point_cloud', 'terrain_model', 'feature_line', 'contour_line']);
const BODY_TYPES = new Set(['tank', 'pump', 'valve', 'gear', 'equipment', 'part', 'assembly']);

function findSelectedNodeName(nodes: TreeNode[] | undefined, id: string): string | null {
  if (!nodes) return null;
  for (const node of nodes) {
    if (node.id === id) return node.name;
    const nested = findSelectedNodeName(node.children, id);
    if (nested) return nested;
  }
  return null;
}

export function ObjectPropertiesPanel({ selectedIds, tree, meshInfo, creatingForm, creationPhase, onSaved, onClose, onExtraChange, onChangeForm, onSubmitCreate, panelMode = 'floating', onToggleMode, onGetMaterial, onSetMaterial }: ObjectPropertiesPanelProps) {
    const { t } = useI18n();
const [object, setObject] = useState<OmniObject | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const [reloadKey, setReloadKey] = useState(0);
  const [saving, setSaving] = useState(false);
  const [propertyDefs, setPropertyDefs] = useState<ObjectPropertyDef[]>([]);
  const [localIfc, setLocalIfc] = useState('');
  const [localDesc, setLocalDesc] = useState('');
  const [material, setMaterial] = useState<MeshMaterial>({ color: '#cccccc', roughness: 0.5, metalness: 0.1 });
  const [bom, setBom] = useState<BomResponse | null>(null);
  const tableRef = useRef<HTMLDivElement | null>(null);

  // A11Y §3: arrow keys move between property rows; Esc leaves the cell.
  const handleTableKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {
    const target = event.target as HTMLElement;
    const row = target.closest<HTMLElement>('[role="row"]');
    if (!row || !tableRef.current) return;
    const rows = Array.from(tableRef.current.querySelectorAll<HTMLElement>('[role="row"]'));
    const index = rows.indexOf(row);
    const focusCell = (nextRow: HTMLElement | undefined, last = false) => {
      if (!nextRow) return;
      const cells = Array.from(nextRow.querySelectorAll<HTMLElement>('[role="cell"]'));
      const cell = last ? cells[cells.length - 1] : cells[0];
      cell?.querySelector<HTMLElement>('input, select, textarea, button')?.focus();
    };
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      focusCell(rows[index + 1]);
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      focusCell(rows[index - 1]);
    } else if (event.key === 'Home') {
      event.preventDefault();
      focusCell(row);
    } else if (event.key === 'End') {
      event.preventDefault();
      focusCell(row, true);
    } else if (event.key === 'Escape') {
      target.blur();
    }
  };

  const selectedCount = selectedIds?.length ?? 0;
  const primaryId = selectedCount === 1 ? selectedIds![0] : null;
  const showSkeleton = useDelayedLoading(loading);

  // Phase 8-4 (ASSEMBLY §1): BOM lines for an Assembly container.
  useEffect(() => {
    let cancelled = false;
    setBom(null);
    if (typeof window !== 'undefined') console.log('[bom] effect', primaryId);
    if (!primaryId) return undefined;
    api
      .objectBom(primaryId)
      .then((res) => {
        if (typeof window !== 'undefined') console.log('[bom] res', JSON.stringify({ root: res.root_object_type, rootId: res.root_id, n: res.rows.length }));
        if (!cancelled && res.root_object_type === 'Assembly' && res.rows.length > 0) {
          setBom(res);
        }
      })
      .catch(() => {
        /* not an assembly, or the server declined — no BOM section */
      });
    return () => {
      cancelled = true;
    };
  }, [primaryId, reloadKey]);

  // Load object + property defs when single selection changes
  useEffect(() => {
    if (!primaryId) {
      setObject(null);
      setPropertyDefs([]);
      setLoading(false);
      setError(null);
      return;
    }
    let cancelled = false;
    setLoading(true);
    setError(null);
    async function load() {
      try {
        const [next, defs] = await Promise.all([
          api.object(primaryId!),
          api.objectTypeProperties((meshInfo?.type ?? '').toLowerCase()).catch(() => [] as ObjectPropertyDef[]),
        ]);
        if (cancelled) return;
        setObject(next);
        if (defs.length) {
          setPropertyDefs(defs);
        } else {
          // Fall back to the object's own ifc_class / inferred type
          const typeName = (next.ifc_class || objectTypeNameOf(next.object_type)).toLowerCase();
          const fallback = await api.objectTypeProperties(typeName).catch(() => [] as ObjectPropertyDef[]);
          if (!cancelled) setPropertyDefs(fallback);
        }
      } catch (err) {
        if (!cancelled) setError(err instanceof Error ? err.message : String(err));
      } finally {
        if (!cancelled) setLoading(false);
      }
    }
    void load();

    // Reactive polling: refresh object data every 2s while selected
    const interval = setInterval(async () => {
      if (cancelled) return;
      try {
        const next = await api.object(primaryId);
        if (!cancelled) setObject(next);
      } catch { /* ignore polling errors */ }
    }, 2000);

    return () => { cancelled = true; clearInterval(interval); };
  }, [primaryId, meshInfo?.type, reloadKey]);

  useEffect(() => {
    if (creatingForm) {
      setLocalIfc(creatingForm.ifcClass);
      setLocalDesc(creatingForm.desc);
    }
  }, [creatingForm?.ifcClass, creatingForm?.desc]);

  useEffect(() => {
    if (primaryId && onGetMaterial) {
      const mat = onGetMaterial(primaryId);
      if (mat) setMaterial(mat);
    }
  }, [primaryId, onGetMaterial]);

  const notifyExtra = useCallback((ifc: string, desc: string) => {
    onExtraChange?.({ ifcClass: ifc, desc });
  }, [onExtraChange]);

  async function save(event: { preventDefault(): void; currentTarget: HTMLFormElement }) {
    event.preventDefault();
    if (!object) return;
    setSaving(true);
    setError(null);
    const form = new FormData(event.currentTarget);
    try {
      await api.updateProperties(object.id, {
        name: String(form.get('name') ?? ''),
        description: String(form.get('description') ?? ''),
        ifc_class: String(form.get('ifc_class') ?? ''),
      });
    } catch (err) {
      setSaving(false);
      setError(err instanceof Error ? err.message : String(err));
      return;
    }
    setSaving(false);
    onSaved();
  }

  async function saveGeoParam(key: string, value: string) {
    if (!object) return;
    try {
      // requestVoid throws on non-ok — the single error contract
      await api.setProperty(object.id, { name: key, value });
      // Optimistic update — next poll will confirm
      onSaved();
    } catch (err) {
      setError(t('props.save_failed', { key, message: err instanceof Error ? err.message : String(err) }));
    }
  }

  // Derive current property values from the live object
  const propertyValues: Record<string, string> = {};
  if (object) {
    for (const [name, pv] of Object.entries(object.properties)) {
      const v = pv?.string_value ?? pv?.double_value?.toString() ?? pv?.int_value?.toString() ?? '';
      if (v) propertyValues[name] = v;
    }
  }

  // === CREATION MODE ===
  if (creatingForm && !primaryId) {
    const ct = creatingForm.objectType;
    const isLinear = LINEAR_TYPES.has(ct);
    const isPoint = POINT_TYPES.has(ct);
    const isBody = BODY_TYPES.has(ct);
    const isCatalog = CATALOG_TYPES.has(ct);
    const isConfiguring = creationPhase === 'configuring';
    const isCreating = creationPhase === 'creating';

    const showPos = isPoint || isBody || (!isLinear && ct !== 'door' && ct !== 'window');
    const posStr = showPos ? `${creatingForm.posX}, ${creatingForm.posY}, ${creatingForm.posZ}` : '';

    const modeClass = panelMode === 'floating' ? 'properties-panel--floating' : 'properties-panel--docked';

    const handleChange = (p: Partial<CreationForm>) => onChangeForm?.(p);

    return (
      <section className={`properties-panel ${modeClass}`}>
        <div className="panel-header">
          <h3>{t('props.editor_title')}</h3>
          <div className="panel-header-actions">
            <button className="mode-toggle" onClick={onToggleMode} title={panelMode === 'floating' ? t('props.mode.to_docked') : t('props.mode.to_floating')}>
              {panelMode === 'floating' ? '⊞' : '⊟'}
            </button>
            <button className="close-btn" onClick={onClose} title={t('props.close')}><IcoClose /></button>
          </div>
        </div>
        {error && <p className="error">{error}</p>}

        <div className="propsets-section">
          <h3>{t('props.section.basic')}</h3>
          <div className="prop-row">
            <span className="prop-label">{t('props.field.type')}</span>
            <input className="prop-value" readOnly value={ct} aria-label={t('props.type')} />
          </div>
          <div className="prop-row">
            <span className="prop-label">{t('props.field.name')}</span>
            <input className="prop-value" value={creatingForm.name} aria-label={t('props.name')} placeholder={`${ct}-...`} onChange={(e) => handleChange({ name: e.target.value })} />
          </div>
          <div className="prop-row">
            <span className="prop-label">{t('props.ifc_class_label')}</span>
            <input className="prop-value" value={localIfc} aria-label={t('props.ifc_class')} onChange={(e) => { setLocalIfc(e.target.value); notifyExtra(e.target.value, localDesc); }} />
          </div>
          <div className="prop-row">
            <span className="prop-label">{t('props.field.description')}</span>
            <textarea className="prop-value-text" value={localDesc} aria-label={t('props.description')} onChange={(e) => { setLocalDesc(e.target.value); notifyExtra(localIfc, e.target.value); }} rows={2} />
          </div>
        </div>

        {isCatalog && (
          <div className="propsets-section">
            <h3>{t('props.section.params')}</h3>
            <CatalogParams form={creatingForm} onChange={handleChange} />
          </div>
        )}

        {(isLinear || posStr) && (
          <div className="propsets-section">
            <h3>{t('props.section.geometry')}</h3>
            {isLinear && (
              <>
                <div className="prop-row">
                  <span className="prop-label">{t('props.field.start')}</span>
                  <input className="prop-value" readOnly value={startStrFrom(creatingForm)} aria-label={t('props.start_point')} />
                </div>
                <div className="prop-row">
                  <span className="prop-label">{t('props.field.end')}</span>
                  <input className="prop-value" readOnly value={endStrFrom(creatingForm)} aria-label={t('props.end_point')} />
                </div>
                <div className="prop-row">
                  <span className="prop-label">{t('props.field.length')}</span>
                  <div className="prop-row-inline">
                    <input className="prop-value" value={creatingForm.length} aria-label={t('props.length')} onChange={(e) => handleChange({ length: e.target.value })} />
                    <span className="prop-value">m</span>
                  </div>
                </div>
              </>
            )}
            {!isLinear && posStr && (
              <div className="prop-row">
                <span className="prop-label">{t('props.field.position')}</span>
                <input className="prop-value" value={posStr} readOnly aria-label={t('props.position')} />
              </div>
            )}
            </div>
        )}

        <div className="propsets-section hint" style={{ padding: '8px', fontSize: '12px', color: '#888' }}>
          {creationPhase === 'picking'
            ? t('props.hint.place')
            : isConfiguring
              ? t('props.hint.configure')
              : t('props.hint.ifc')}
        </div>

        <div className="form-actions">
          <button className="primary" disabled={isCreating} onClick={onSubmitCreate}>
            {isCreating ? t('props.create.saving') : t('props.create.submit')}
          </button>
        </div>
      </section>
    );
  }

  // === MULTI-SELECTION MODE ===
  if (selectedCount > 1) {
    const modeClass = panelMode === 'floating' ? 'properties-panel--floating' : 'properties-panel--docked';
    return (
      <section className={`properties-panel ${modeClass}`}>
        <div className="panel-header">
          <h3>{selectedCount} objects selected</h3>
          <div className="panel-header-actions">
            <button className="mode-toggle" onClick={onToggleMode} title={panelMode === 'floating' ? t('props.mode.to_docked') : t('props.mode.to_floating')}>
              {panelMode === 'floating' ? '⊞' : '⊟'}
            </button>
            <button className="close-btn" onClick={onClose} title={t('props.close')}><IcoClose /></button>
          </div>
        </div>
        <div className="propsets-section">
          <p style={{ color: '#888', padding: '8px' }}>
            {selectedCount} objects are currently selected. Use Ctrl+click or box selection to modify the selection. Press Delete to remove selected objects.
          </p>
        </div>
      </section>
    );
  }

  // === NORMAL MODE: single object ===
  if (!object) {
    if (error) {
      return (
        <section className="properties-panel">
          <div className="panel-state panel-state--error" role="alert">
            <p>{error}</p>
            <button type="button" onClick={() => setReloadKey((k) => k + 1)}>{t('props.retry')}</button>
          </div>
        </section>
      );
    }
    if (loading || showSkeleton) {
      // PRF-02: paint the panel frame immediately on selection; the object
      // details stream in behind the skeleton instead of waiting on the API.
      const title = findSelectedNodeName(tree, primaryId ?? '') ?? t('props.loading_properties');
      return (
        <section
          className={`properties-panel ${panelMode === 'floating' ? 'properties-panel--floating' : 'properties-panel--docked'}`}
          aria-busy="true"
          aria-label={t('props.loading_properties')}
        >
          <div className="panel-header">
            <h3>{title}</h3>
            <div className="panel-header-actions">
              <button className="mode-toggle" onClick={onToggleMode} title={panelMode === 'floating' ? t('props.mode.to_docked') : t('props.mode.to_floating')}>
                {panelMode === 'floating' ? '⊞' : '⊟'}
              </button>
              <button className="close-btn" onClick={onClose} title={t('props.close')}><IcoClose /></button>
            </div>
          </div>
          {loading && <div className="panel-loading-line" aria-hidden="true" />}
          {showSkeleton && <SkeletonLines count={8} />}
        </section>
      );
    }
    return (
      <section className="properties-panel">
        <div className="panel-state">{t('props.select_hint')}</div>
      </section>
    );
  }

  const bbox = meshInfo?.bbox || [[0, 0, 0], [0, 0, 0]];
  const size = [
    (bbox[1][0] - bbox[0][0]).toFixed(2),
    (bbox[1][1] - bbox[0][1]).toFixed(2),
    (bbox[1][2] - bbox[0][2]).toFixed(2),
  ];

  const typeName = meshInfo?.type || object.ifc_class || '';
  const objectTypeLower = (meshInfo?.type || '').toLowerCase();
  const isLinear = LINEAR_TYPES.has(objectTypeLower);

  const startPoint = propertyValues['start_point'] || '';
  const endPoint = propertyValues['end_point'] || '';

  const modeClass = panelMode === 'floating' ? 'properties-panel--floating' : 'properties-panel--docked';

  // Collapse the mesh-info group from the data-driven property panel
  const collapsedGroups = new Set<string>([t('props.group_geometry')]);

  return (
    <section className={`properties-panel ${modeClass}`} key={object.id}>
      <div className="panel-header">
        <h3>{object.name || 'Properties'}</h3>
        <div className="panel-header-actions">
          <button className="mode-toggle" onClick={onToggleMode} title={panelMode === 'floating' ? t('props.mode.to_docked') : t('props.mode.to_floating')}>
            {panelMode === 'floating' ? '⊞' : '⊟'}
          </button>
          <button className="close-btn" onClick={onClose} title={t('props.close')}><IcoClose /></button>
        </div>
      </div>
      {loading && <div className="panel-loading-line" aria-hidden="true" />}
      {error && (
        <div className="panel-state panel-state--error" role="alert">
          <p>{error}</p>
          <button type="button" onClick={() => setReloadKey((k) => k + 1)}>{t('props.retry')}</button>
        </div>
      )}

      <form onSubmit={(event) => void save(event)}>
        <div ref={tableRef} role="table" aria-label={t('props.object_properties')} aria-rowcount={3 + (meshInfo ? 5 : 0)} aria-colcount={2} onKeyDown={handleTableKeyDown}>
        <div className="prop-row" role="row"><span className="prop-label" role="rowheader">Type</span><span className="prop-cell" role="cell"><input aria-label={t('props.type')} className="prop-value" readOnly value={typeName} /></span></div>
        <div className="prop-row" role="row"><span className="prop-label" role="rowheader">Name</span><span className="prop-cell" role="cell"><input aria-label={t('props.name')} className="prop-value" name="name" key={`name-${object.id}`} defaultValue={object.name} /></span></div>
        <div className="prop-row" role="row"><span className="prop-label" role="rowheader">IFC Class</span><span className="prop-cell" role="cell"><input aria-label={t('props.ifc_class')} className="prop-value" name="ifc_class" key={`ifc-${object.id}`} defaultValue={object.ifc_class} /></span></div>
        {meshInfo && (
          <>
            <div className="prop-row" role="row"><span className="prop-label" role="rowheader">Triangles</span><span className="prop-cell" role="cell"><input aria-label={t('props.triangles')} className="prop-value" readOnly value={meshInfo.tcount} /></span></div>
            <div className="prop-row" role="row"><span className="prop-label" role="rowheader">Vertices</span><span className="prop-cell" role="cell"><input aria-label={t('props.vertices')} className="prop-value" readOnly value={meshInfo.vcount} /></span></div>
            <div className="prop-row" role="row"><span className="prop-label" role="rowheader">Size (XYZ)</span><span className="prop-cell" role="cell"><input aria-label={t('props.size_xyz')} className="prop-value" readOnly value={`${size[0]} × ${size[1]} × ${size[2]}`} /></span></div>
            <div className="prop-row" role="row"><span className="prop-label" role="rowheader">BBox Min</span><span className="prop-cell" role="cell"><input aria-label={t('props.bbox_min')} className="prop-value" readOnly value={`${bbox[0][0].toFixed(2)}, ${bbox[0][1].toFixed(2)}, ${bbox[0][2].toFixed(2)}`} /></span></div>
            <div className="prop-row" role="row"><span className="prop-label" role="rowheader">BBox Max</span><span className="prop-cell" role="cell"><input aria-label={t('props.bbox_max')} className="prop-value" readOnly value={`${bbox[1][0].toFixed(2)}, ${bbox[1][1].toFixed(2)}, ${bbox[1][2].toFixed(2)}`} /></span></div>
          </>
        )}
        </div>
{onGetMaterial && onSetMaterial && primaryId && (
          <div className="propsets-section">
            <h3>{t('props.section.material')}</h3>
            <div className="prop-row">
              <span className="prop-label">{t('props.field.color')}</span>
              <input className="prop-value" type="color" value={material.color} aria-label={t('props.color')}
                onChange={(e) => {
                  const next = { ...material, color: e.target.value };
                  setMaterial(next);
                  onSetMaterial(primaryId, next);
                }}
              />
            </div>
            <div className="prop-row">
              <span className="prop-label">{t('props.field.roughness')}</span>
              <input className="prop-value" type="range" min="0" max="1" step="0.01" value={material.roughness} aria-label={t('props.roughness')}
                onChange={(e) => {
                  const next = { ...material, roughness: parseFloat(e.target.value) };
                  setMaterial(next);
                  onSetMaterial(primaryId, next);
                }}
              />
              <span className="prop-value" style={{ width: 32, textAlign: 'right' }}>{material.roughness.toFixed(2)}</span>
            </div>
            <div className="prop-row">
              <span className="prop-label">{t('props.field.metalness')}</span>
              <input className="prop-value" type="range" min="0" max="1" step="0.01" value={material.metalness} aria-label={t('props.metalness')}
                onChange={(e) => {
                  const next = { ...material, metalness: parseFloat(e.target.value) };
                  setMaterial(next);
                  onSetMaterial(primaryId, next);
                }}
              />
              <span className="prop-value" style={{ width: 32, textAlign: 'right' }}>{material.metalness.toFixed(2)}</span>
            </div>
          </div>
        )}
        <div className="prop-row">
          <span className="prop-label">{t('props.description_label')}</span>
          <textarea className="prop-value-text" name="description" aria-label={t('props.description')} key={`desc-${object.id}`} defaultValue={object.description} rows={2} />
        </div>
        {bom && (
          <div className="propsets-section">
            <h3>{t('props.section.bom')}</h3>
            <div role="table" aria-label={t('props.bill_of_materials')} aria-colcount={5} aria-rowcount={bom.rows.length + 1}>
              <div className="bom-row bom-row-head" role="row">
                <span role="columnheader">{t('props.bom.col_object')}</span>
                <span role="columnheader">{t('props.bom.col_type')}</span>
                <span role="columnheader">{t('props.bom.col_source')}</span>
                <span role="columnheader">{t('props.bom.col_volume')}</span>
                <span role="columnheader">{t('props.bom.col_mass')}</span>
              </div>
              {bom.rows.map((row) => (
                <div className="bom-row" role="row" key={row.object_id}>
                  <span role="cell" title={row.name}>{row.name}</span>
                  <span role="cell">{row.object_type}</span>
                  <span role="cell">{row.component_def_id ? t('props.bom.source_catalog') : row.kind === 'part' ? t('props.bom.source_part') : t('props.bom.source_proxy')}</span>
                  <span role="cell" title={row.bbox_volume_m3 != null ? `bbox ${row.bbox_volume_m3} m³` : undefined}>
                    {row.volume_m3 != null ? row.volume_m3.toFixed(3) : '—'}
                  </span>
                  <span role="cell" title={row.material_name ?? undefined}>
                    {row.mass_kg != null ? row.mass_kg.toFixed(2) : '—'}
                  </span>
                </div>
              ))}
            </div>
            <small className="hint">
              {t('props.bom.total', {
                volume: bom.totals.total_volume_m3.toFixed(3),
                mass: bom.totals.total_mass_kg != null ? bom.totals.total_mass_kg.toFixed(2) : '—',
                bbox: bom.totals.total_bbox_volume_m3.toFixed(2),
              })}
            </small>
          </div>
        )}
        <div className="form-actions">
          <button type="submit" disabled={saving}>{saving ? 'Saving...' : 'Save'}</button>
        </div>
      </form>

      {/* Data-driven property definitions — replaces the old TYPE_PARAMS system */}
      <PropertyDefPanel
        defs={propertyDefs}
        values={propertyValues}
        onChange={saveGeoParam}
        collapsedGroups={collapsedGroups}
      />

      {/* Linear geometry params (start/end points) — still rendered alongside the data-driven panel */}
      {isLinear && (startPoint || endPoint) && (
        <div className="propsets-section">
          <h3>{t('props.section.linear')}</h3>
          {startPoint && (
            <ParamRow label={t('props.field.start')} value={startPoint} onChange={(v) => saveGeoParam('start_point', v)} />
          )}
          {endPoint && (
            <ParamRow label={t('props.field.end')} value={endPoint} onChange={(v) => saveGeoParam('end_point', v)} />
          )}
        </div>
      )}

      {object.catalog_ref && (
        <div className="propsets-section">
          <h3>{t('props.section.catref')}</h3>
          <div className="prop-row"><span className="prop-label">{t('props.field.component')}</span><input className="prop-value" readOnly value={object.catalog_ref.component_def_id} /></div>
          {object.catalog_ref.series_id && (
            <div className="prop-row"><span className="prop-label">{t('props.field.series')}</span><input className="prop-value" readOnly value={object.catalog_ref.series_id} /></div>
          )}
          {object.catalog_ref.selector_path.length > 0 && (
            <div className="prop-row"><span className="prop-label">{t('props.field.selection_path')}</span><input className="prop-value" readOnly value={object.catalog_ref.selector_path.join(' → ')} /></div>
          )}
          {Object.keys(object.catalog_ref.param_values).length > 0 && (
            <details className="propset" open>
              <summary className="propset-title">{t('props.section.params')}</summary>
              {Object.entries(object.catalog_ref.param_values).map(([k, v]) => (
                <div key={k} className="propset-prop">
                  <span className="propset-prop-name">{k}</span>
                  <span className="propset-prop-value">{v.toFixed(3)}</span>
                </div>
              ))}
            </details>
          )}
        </div>
      )}

      {object.property_sets.length > 0 && (
        <div className="propsets-section">
          <h3>IFC Property Sets ({object.property_sets.length})</h3>
          {object.property_sets.map((set) => (
            <details key={set.name} className="propset" open>
              <summary className="propset-title">{set.name}</summary>
              {set.properties.length === 0 && <div className="propset-empty">(no properties)</div>}
              {set.properties.map((prop) => (
                <div key={prop.name} className="propset-prop">
                  <span className="propset-prop-name">{prop.name}</span>
                  <span className="propset-prop-value">
                    {prop.value?.string_value ?? prop.value?.double_value?.toFixed(3) ?? prop.value?.int_value ?? String(prop.value?.bool_value ?? '')}
                  </span>
                </div>
              ))}
            </details>
          ))}
        </div>
      )}
    </section>
  );
}

function ParamRow({ label, value, onChange }: { label: string; value: string; onChange: (v: string) => Promise<void> }) {
  const [saving, setSaving] = useState(false);
  const [local, setLocal] = useState(value);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => { setLocal(value); }, [value]);

  async function handleBlur() {
    if (local === value) return;
    setSaving(true);
    await onChange(local);
    setSaving(false);
  }

  return (
    <div className="prop-row">
      <span className="prop-label">{label}</span>
      <input
        ref={inputRef}
        className="prop-value"
        value={local}
        onChange={(e) => setLocal(e.target.value)}
        onBlur={() => void handleBlur()}
        onKeyDown={(e) => { if (e.key === 'Enter') (e.target as HTMLInputElement).blur(); }}
      />
      {saving && <span className="prop-saving">...</span>}
    </div>
  );
}

function startStrFrom(form: CreationForm): string {
  return `${form.startX}, ${form.startY}, ${form.startZ}`;
}

function endStrFrom(form: CreationForm): string {
  return `${form.endX}, ${form.endY}, ${form.endZ}`;
}

const OBJECT_TYPE_NAMES: Record<number, string> = {
  3: 'wall', 4: 'beam', 5: 'column', 6: 'slab', 7: 'door', 8: 'window',
  9: 'stair', 10: 'roof', 11: 'floor', 12: 'duct', 13: 'cable_tray',
  14: 'air_terminal', 17: 'road', 18: 'bridge', 19: 'tunnel',
  26: 'pipe_civil', 28: 'tank', 29: 'pump', 30: 'valve',
  34: 'pipe_plant', 40: 'part', 41: 'assembly', 45: 'gear',
};

function objectTypeNameOf(objectType: number): string {
  return OBJECT_TYPE_NAMES[objectType] ?? 'generic';
}