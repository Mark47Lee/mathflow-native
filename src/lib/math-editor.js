// Presentation-only input templates. No evaluation or simplification.
const item = (label, name, latex) => Object.freeze({label,name,latex});
export const groups = Object.freeze([
  {name:'Основные',keys:[item('x','Переменная x','x'),item('y','Переменная y','y'),...Array.from('0123456789',n=>item(n,n,n)),item('+','Плюс','+'),item('−','Минус','-'),item('×','Умножение','\\times'),item('÷','Деление','\\div'),item('=','Равно','='),item('≠','Не равно','\\ne'),item('≤','Меньше или равно','\\le'),item('≥','Больше или равно','\\ge'),item('(', 'Левая скобка','('),item(')','Правая скобка',')'),item('.','Десятичная точка','.'),item(',','Запятая',',')]},
  {name:'Структуры',keys:[item('a/b','Дробь','\\frac{#?}{#?}'),item('xⁿ','Степень','^{#?}'),item('xₙ','Нижний индекс','_{#?}'),item('√','Квадратный корень','\\sqrt{#?}'),item('ⁿ√','Корень n-й степени','\\sqrt[#?]{#?}'),item('|x|','Модуль','\\left|#?\\right|'),item('∫','Интеграл','\\int_{#?}^{#?}#?'),item('∑','Сумма','\\sum_{#?}^{#?}#?'),item('lim','Предел','\\lim_{#?}#?'),item('▦','Матрица 2 на 2','\\begin{pmatrix}#?&#?\\\\#?&#?\\end{pmatrix}'),item('sin','Синус','\\sin'),item('cos','Косинус','\\cos'),item('tan','Тангенс','\\tan'),item('log','Логарифм','\\log')]},
  {name:'Символы',keys:[item('α','Альфа','\\alpha'),item('β','Бета','\\beta'),item('γ','Гамма','\\gamma'),item('δ','Дельта','\\delta'),item('θ','Тета','\\theta'),item('λ','Лямбда','\\lambda'),item('μ','Мю','\\mu'),item('π','Пи','\\pi'),item('σ','Сигма','\\sigma'),item('φ','Фи','\\phi'),item('ω','Омега','\\omega'),item('∞','Бесконечность','\\infty'),item('→','Стрелка','\\to'),item('±','Плюс-минус','\\pm'),item('∂','Частная производная','\\partial')]}
].map(g=>Object.freeze({...g,keys:Object.freeze(g.keys)})));
export const MAX_LATEX=100000;
export function acceptsLatex(value){return typeof value==='string'&&value.length<=MAX_LATEX;}
// MathML is copied as plain text, never inserted into the DOM.
export function mathMLDocument(fragment){
  if(typeof fragment!=='string'||!fragment.trim())throw new Error('Пустой MathML');
  const text=fragment.trim();
  if(/^<math(?:\s|>)/.test(text)&&/<\/math>\s*$/.test(text))return text;
  return `<math xmlns="http://www.w3.org/1998/Math/MathML">${text}</math>`;
}
