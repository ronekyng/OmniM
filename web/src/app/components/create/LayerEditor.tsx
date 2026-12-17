import { useEffect, useState } from 'react';
import type { LayerDefInput } from '../../../shared/types';
import { MATERIAL_CATEGORY_KEYS } from '../../../shared/types';
import { api } from '../../../shared/api';
import type { Material } from '../../../shared/types';
import { DEFAULT_LAYERS_WALL, DEFAULT_LAYERS_SLAB } from '../../../shared/types/creation';
import { MaterialBrowser } from './MaterialBrowser';
import { IcoChevronDown, IcoChevronRight, IcoChevronUp } from '../Icons';
import { useI18n } from '../../../shared/i18n';

type Props = {
  value: LayerDefInput[];
  /** Whether the layers stack along the wall normal (wall/roof) or vertically (slab/floor). */
  mode: 'wall' | 'slab';
  onChange: (layers: LayerDefInput[]) => void;
};



const WALL_TEMPLATES: { name: string; layers: () => LayerDefInput[] }[] = [
  {
    name: '外墙（保温）',
    layers: () => [
      { name: '内饰面', thickness: 20, material_id: 'Mortar', material_name: '水泥砂浆', function: 'finish', color: '#cfc9bd' },
      { name: '结构层', thickness: 200, material_id: 'C30/37', material_name: 'C30/37 混凝土', function: 'structural', color: '#b0aaa0' },
      { name: '保温层', thickness: 60, material_id: 'XPS-100', material_name: '挤塑聚苯板 XPS', function: 'insulation', color: '#f0d060' },
      { name: '外饰面', thickness: 20, material_id: 'Mortar', material_name: '水泥砂浆', function: 'finish', color: '#c9c2b4' },
    ],
  },
  {
    name: '内墙',
    layers: () => DEFAULT_LAYERS_WALL.map((l) => ({ ...l })),
  },
  {
    name: '隔墙',
    layers: () => [
      { name: '面层', thickness: 15, material_id: 'Mortar', material_name: '水泥砂浆', function: 'finish', color: '#cfc9bd' },
      { name: '砌块', thickness: 100, material_id: 'Block', material_name: '加气混凝土砌块', function: 'structural', color: '#b8b8b4' },
      { name: '面层', thickness: 15, material_id: 'Mortar', material_name: '水泥砂浆', function: 'finish', color: '#cfc9bd' },
    ],
  },
];

const SLAB_TEMPLATES: { name: string; layers: () => LayerDefInput[] }[] = [
  {
    name: '标准楼板',
    layers: () => DEFAULT_LAYERS_SLAB.map((l) => ({ ...l })),
  },
  {
    name: '保温屋面',
    layers: () => [
      { name: '结构层', thickness: 200, material_id: 'C30/37', material_name: 'C30/37 混凝土', function: 'structural', color: '#b0aaa0' },
      { name: '找坡层', thickness: 50, material_id: 'Mortar', material_name: '水泥砂浆', function: 'finish', color: '#cfc9bd' },
      { name: '保温层', thickness: 80, material_id: 'XPS-100', material_name: '挤塑聚苯板 XPS', function: 'insulation', color: '#f0d060' },
      { name: '防水层', thickness: 4, material_id: 'XPS-100', material_name: 'SBS 防水卷材', function: 'waterproof', color: '#5a5a5e' },
    ],
  },
];

/** Layer structure editor for multi-layer composite members (dev plan §2.1).
 *  Supports: add/remove layers, thickness sliders, material selection,
 *  function tagging, templates, and a visual section preview. */
export function LayerEditor({ value, mode, onChange }: Props) {
    const { t } = useI18n();
    const catLabel = (c: number): string => {
      const k = MATERIAL_CATEGORY_KEYS[c];
      return k ? t(k as never) : String(c);
    };
const [materials, setMaterials] = useState<Material[]>([]);
  const [expanded, setExpanded] = useState(true);
  const [pickerIndex, setPickerIndex] = useState<number | null>(null);

  useEffect(() => {
    api.listMaterials()
      .then(setMaterials)
      .catch(() => setMaterials([]));
  }, []);

  const materialById = (id: string): Material | undefined => materials.find((m) => m.id === id);

  const updateLayer = (index: number, patch: Partial<LayerDefInput>) => {
    onChange(value.map((l, i) => (i === index ? { ...l, ...patch } : l)));
  };

  const removeLayer = (index: number) => {
    onChange(value.filter((_, i) => i !== index));
  };

  const moveLayer = (index: number, dir: -1 | 1) => {
    const target = index + dir;
    if (target < 0 || target >= value.length) return;
    const next = [...value];
    [next[index], next[target]] = [next[target], next[index]];
    onChange(next);
  };

  const addLayer = () => {
    onChange([...value, {
      name: '新层',
      thickness: 20,
      material_id: 'C30/37',
      material_name: 'C30/37 混凝土',
      function: 'structural',
      color: '#9d968a',
    }]);
  };

  const applyTemplate = (layers: LayerDefInput[]) => {
    onChange(layers.map((l) => ({ ...l })));
  };

  const totalThickness = value.reduce((sum, l) => sum + (l.thickness || 0), 0);
  const templates = mode === 'wall' ? WALL_TEMPLATES : SLAB_TEMPLATES;

  return (
    <div className="layer-editor">
      <div className="layer-editor-header" onClick={() => setExpanded((v) => !v)}>
        <span className="layer-editor-title">{t('create.layer.title')}</span>
        <span className="layer-editor-meta">{t('create.layer.count', { count: value.length })} · {totalThickness} mm</span>
        <span className="layer-editor-toggle">{expanded ? <IcoChevronDown /> : <IcoChevronRight />}</span>
      </div>

      {expanded && (
        <>
          <div className="layer-editor-templates">
            {templates.map((tpl) => (
              <button
                key={tpl.name}
                className="layer-template-btn"
                type="button"
                onClick={() => applyTemplate(tpl.layers())}
                title={t('create.layer.template.apply', { name: tpl.name })}
              >
                {tpl.name}
              </button>
            ))}
          </div>

          <div className="layer-section-preview">
            {value.length === 0 && <div className="layer-preview-empty">{t('create.layer.none')}</div>}
            {value.map((l, i) => (
              <div
                key={i}
                className="layer-preview-slice"
                style={{
                  flex: l.thickness || 1,
                  background: l.color || '#999',
                  height: '100%',
                }}
                title={`${l.name} (${l.thickness}mm)`}
              />
            ))}
          </div>

          <div className="layer-list">
            {value.map((l, i) => (
              <div key={i} className="layer-card">
                <div className="layer-card-head">
                  <span className="layer-swatch" style={{ background: l.color || '#999' }} />
                  <span className="layer-card-title">{l.name || t('create.layer.nth', { n: i + 1 })}</span>
                  <div className="layer-card-actions">
                    <button type="button" className="layer-move-btn" disabled={i === 0} onClick={() => moveLayer(i, -1)} title={t('create.layer.up')}><IcoChevronUp /></button>
                    <button type="button" className="layer-move-btn" disabled={i === value.length - 1} onClick={() => moveLayer(i, 1)} title={t('create.layer.down')}><IcoChevronDown /></button>
                    <button type="button" className="layer-del-btn" onClick={() => removeLayer(i)} title={t('create.layer.delete')}>×</button>
                  </div>
                </div>

                <div className="layer-card-field">
                  <span className="layer-field-label">{t('create.layer.material')}</span>
                  <select
                    className="layer-material-select"
                    aria-label={`Layer ${i + 1} material`}
                    value={l.material_id}
                    onChange={(e) => {
                      const mat = materialById(e.target.value);
                      updateLayer(i, { material_id: e.target.value, material_name: mat?.name || e.target.value, color: mat?.color ? `rgb(${Math.round(mat.color.r * 255)},${Math.round(mat.color.g * 255)},${Math.round(mat.color.b * 255)})` : l.color });
                    }}
                  >
                    <option value="">{t('create.layer.opt_none')}</option>
                    {materials.map((m) => (
                      <option key={m.id} value={m.id}>
                        {m.name}（{catLabel(m.category)}）
                      </option>
                    ))}
                  </select>
                  <button type="button" className="layer-browse-btn" onClick={() => setPickerIndex(i)} title={t('create.layer.browse_material')}>⋯</button>
                </div>

                <div className="layer-card-field">
                  <span className="layer-field-label">{t('create.layer.thickness')}</span>
                  <input
                    type="range"
                    className="layer-thickness-slider"
                    aria-label={`Layer ${i + 1} thickness slider`}
                    min={1}
                    max={400}
                    step={1}
                    value={l.thickness}
                    onChange={(e) => updateLayer(i, { thickness: parseInt(e.target.value, 10) })}
                  />
                  <input
                    type="number"
                    className="layer-thickness-input"
                    aria-label={`Layer ${i + 1} thickness`}
                    min={1}
                    max={1000}
                    value={l.thickness}
                    onChange={(e) => updateLayer(i, { thickness: parseInt(e.target.value || '0', 10) })}
                  />
                  <span className="layer-unit">mm</span>
                </div>

                <div className="layer-card-field">
                  <span className="layer-field-label">{t('create.layer.function')}</span>
                  <select
                    className="layer-function-select"
                    aria-label={`Layer ${i + 1} function`}
                    value={l.function}
                    onChange={(e) => updateLayer(i, { function: e.target.value })}
                  >
                    <option value="structural">{t('create.layer.fn_structural')}</option>
                    <option value="insulation">{t('create.layer.fn_insulation')}</option>
                    <option value="finish">{t('create.layer.fn_finish')}</option>
                    <option value="membrane">{t('create.layer.fn_membrane')}</option>
                    <option value="vapor">{t('create.layer.fn_vapor')}</option>
                    <option value="cladding">{t('create.layer.fn_cladding')}</option>
                  </select>
                  <input
                    type="text"
                    className="layer-name-input"
                    aria-label={`Layer ${i + 1} name`}
                    placeholder={t('create.layer.name_ph')}
                    value={l.name}
                    onChange={(e) => updateLayer(i, { name: e.target.value })}
                  />
                </div>
              </div>
            ))}
          </div>

          <button type="button" className="layer-add-btn" onClick={addLayer}>+ {t('create.layer.add')}</button>
        </>
      )}

      {pickerIndex !== null && (
        <div className="layer-picker-overlay" onClick={() => setPickerIndex(null)}>
          <div className="layer-picker-panel" onClick={(e) => e.stopPropagation()}>
            <MaterialBrowser
              selectedId={value[pickerIndex]?.material_id}
              onSelect={(mat) => {
                updateLayer(pickerIndex, {
                  material_id: mat.id,
                  material_name: mat.name,
                  color: mat.color ? `rgb(${Math.round(mat.color.r * 255)},${Math.round(mat.color.g * 255)},${Math.round(mat.color.b * 255)})` : value[pickerIndex]?.color,
                });
                setPickerIndex(null);
              }}
              onClose={() => setPickerIndex(null)}
            />
          </div>
        </div>
      )}
    </div>
  );
}
