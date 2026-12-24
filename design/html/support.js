// Runs the design files in a plain browser: open any .dc.html file directly.
//
// A file holds a template in <x-dc> and a Component class in a
// <script type="text/x-dc">. This fills {{name}} from renderVals(), shows
// <sc-if value>, repeats <sc-for list as>, and binds onClick and onChange.
class DCLogic {
  setState(change) {
    Object.assign(this.state, change);
    this.redraw();
  }
}

addEventListener('DOMContentLoaded', () => {
  const root = document.querySelector('x-dc');
  const template = root.cloneNode(true);
  const code = document.querySelector('script[type="text/x-dc"]').textContent;
  const logic = new (new Function('DCLogic', code + '\nreturn Component;')(DCLogic))();

  const lookup = (path, scope) => {
    path = path.trim();
    if (path === 'true' || path === 'false') return path === 'true';
    return path.split('.').reduce((value, key) => value?.[key], scope);
  };
  const whole = (text) => /^\s*\{\{([^}]*)\}\}\s*$/.exec(text)?.[1];
  const fill = (text, scope) => text.replace(/\{\{([^}]*)\}\}/g, (_, p) => lookup(p, scope) ?? '');

  const build = (node, scope) => {
    if (node.nodeType === Node.TEXT_NODE) return [document.createTextNode(fill(node.data, scope))];
    if (node.nodeType !== Node.ELEMENT_NODE) return [];
    const children = (inner) => [...node.childNodes].flatMap((child) => build(child, inner));
    const name = node.localName;
    if (name === 'sc-if') return lookup(whole(node.getAttribute('value')), scope) ? children(scope) : [];
    if (name === 'sc-for') {
      const list = lookup(whole(node.getAttribute('list')), scope) ?? [];
      return list.flatMap((item) => children({ ...scope, [node.getAttribute('as')]: item }));
    }
    const copy = node.cloneNode(false);
    for (const { name: attr, value } of [...node.attributes]) {
      if (!value.includes('{{')) continue;
      const path = whole(value);
      const result = path === undefined ? fill(value, scope) : lookup(path, scope);
      const key = attr.toLowerCase();
      copy.removeAttribute(attr);
      if (key.startsWith('on')) copy.addEventListener(key.slice(2), result);
      else if (key === 'defaultchecked') copy.toggleAttribute('checked', !!result);
      else if (key === 'disabled') copy.toggleAttribute('disabled', !!result);
      else copy.setAttribute(attr, result ?? '');
    }
    copy.append(...children(scope));
    return [copy];
  };

  logic.redraw = () => {
    const inputs = () => [...root.querySelectorAll('input')];
    const checked = inputs().map((input) => input.checked);
    const scope = logic.renderVals();
    root.replaceChildren(...[...template.childNodes].flatMap((child) => build(child, scope)));
    if (logic.drawn) inputs().forEach((input, i) => (input.checked = checked[i]));
    logic.drawn = true;
  };
  logic.redraw();
});
