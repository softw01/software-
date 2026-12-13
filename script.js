// Add your WhatsApp number in international format, with digits only.
const whatsappNumber = '';

const form = document.querySelector('#contact-form');
const note = document.querySelector('#form-note');
document.querySelector('#year').textContent = new Date().getFullYear();

if (/^\d{8,15}$/.test(whatsappNumber)) {
  form.querySelector('button[type=submit]').disabled = false;
  note.textContent = 'Your message will open in WhatsApp for you to send.';
}

form.addEventListener('submit', (event) => {
  event.preventDefault();
  if (!/^\d{8,15}$/.test(whatsappNumber)) {
    note.textContent = 'Contact details are being set up. Please check back soon.';
    return;
  }
  const data = new FormData(form);
  const message = `Hello! I'd like to talk about a website.\n\nName: ${data.get('name')}\nBusiness: ${data.get('business')}\nProject: ${data.get('project')}`;
  const url = `https://wa.me/${whatsappNumber}?text=${encodeURIComponent(message)}`;
  window.open(url, '_blank', 'noopener,noreferrer');
  note.textContent = 'Your WhatsApp conversation is ready to send.';
});

const menuButton = document.querySelector('.menu-toggle');
const nav = document.querySelector('#main-nav');
function closeMenu() {
  menuButton.setAttribute('aria-expanded', 'false');
  menuButton.setAttribute('aria-label', 'Open menu');
  nav.classList.remove('is-open');
}
menuButton.addEventListener('click', () => {
  const opening = menuButton.getAttribute('aria-expanded') !== 'true';
  menuButton.setAttribute('aria-expanded', String(opening));
  menuButton.setAttribute('aria-label', opening ? 'Close menu' : 'Open menu');
  nav.classList.toggle('is-open', opening);
});
nav.addEventListener('click', (event) => {
  if (event.target.closest('a')) closeMenu();
});
document.addEventListener('keydown', (event) => {
  if (event.key === 'Escape' && menuButton.getAttribute('aria-expanded') === 'true') {
    closeMenu();
    menuButton.focus();
  }
});

if ('IntersectionObserver' in window && window.matchMedia('(prefers-reduced-motion: no-preference)').matches) {
  const elements = document.querySelectorAll('.reveal');
  const observer = new IntersectionObserver((entries, activeObserver) => {
    entries.forEach((entry) => {
      if (entry.isIntersecting) {
        entry.target.classList.add('is-visible');
        activeObserver.unobserve(entry.target);
      }
    });
  }, { threshold: 0.08 });
  elements.forEach((element) => observer.observe(element));
  document.documentElement.classList.add('motion-ready');
}

// Add a subtle sense of depth for visitors using a fine pointer.
const heroArt = document.querySelector('.hero-art');
const motionQuery = window.matchMedia('(prefers-reduced-motion: no-preference)');
const pointerQuery = window.matchMedia('(hover: hover) and (pointer: fine)');
let artFrame;
heroArt.addEventListener('pointermove', (event) => {
  if (!motionQuery.matches || !pointerQuery.matches) return;
  const bounds = heroArt.getBoundingClientRect();
  const x = (event.clientX - bounds.left) / bounds.width - 0.5;
  const y = (event.clientY - bounds.top) / bounds.height - 0.5;
  cancelAnimationFrame(artFrame);
  artFrame = requestAnimationFrame(() => {
    heroArt.style.setProperty('--pointer-x', `${x * 12}px`);
    heroArt.style.setProperty('--pointer-y', `${y * 12}px`);
  });
});
heroArt.addEventListener('pointerleave', () => {
  cancelAnimationFrame(artFrame);
  heroArt.style.removeProperty('--pointer-x');
  heroArt.style.removeProperty('--pointer-y');
});
