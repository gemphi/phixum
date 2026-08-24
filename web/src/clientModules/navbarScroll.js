/**
 * Client module to dynamically toggle 'navbar--scrolled' class on window scroll
 */
import ExecutionEnvironment from '@docusaurus/ExecutionEnvironment';

if (ExecutionEnvironment.canUseDOM) {
  const updateNavbarScroll = () => {
    const navbar = document.querySelector('.navbar');
    if (!navbar) return;
    if (window.scrollY > 20) {
      navbar.classList.add('navbar--scrolled');
    } else {
      navbar.classList.remove('navbar--scrolled');
    }
  };

  window.addEventListener('scroll', updateNavbarScroll, { passive: true });
  window.addEventListener('load', updateNavbarScroll);
  document.addEventListener('DOMContentLoaded', updateNavbarScroll);
}
