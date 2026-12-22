import { useEffect } from 'react';
import { createRoot } from 'react-dom/client';
import { useDiagram } from 'likec4/react';
import { LikeC4View as Normal } from './normal.mjs';
import { LikeC4View as Bypass } from './bypass.mjs';
import { setup } from './demo/flow.js';
import { capture } from './trace.js';

// Let LikeC4 own selection, layout and drawing. Node IDs belong to the report,
// not the animation: look them up in the displayed view, never by position.
function Trace({ active }: { active?: string }) {
  const diagram = useDiagram();
  useEffect(() => {
    const node = diagram.currentView.nodes.find(n => n.title.replace(/^violation: /, '') === active);
    if (node) diagram.highlightNode(node.id);
    else diagram.unhighlightAll();
  }, [active, diagram]);
  return null;
}

const scene = document.getElementById('scene')!;
const root = createRoot(scene);
const interactive = Boolean(document.getElementById('run'));
function render(direct: boolean, mode: string, active?: string) {
  const View = direct ? Bypass : Normal;
  root.render(
    <View key={mode} viewId={`site_${mode}`} colorScheme="light" background="transparent"
      keepAspectRatio={false} fitViewPadding="12px" browser={interactive ? false : { controls: true }}>
      <Trace active={active} />
    </View>
  );
}
if (interactive) setup(render, capture);
else render(scene.dataset.variant === 'bypass', scene.dataset.view ?? 'desired');
