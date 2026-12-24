// Entrada da interface.
import '@fontsource-variable/sofia-sans-semi-condensed/index.css';
import '@fontsource-variable/jetbrains-mono/index.css';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './App';
import { applyTheme, savedTheme } from './lib/theme';
import './styles/tokens.css';
import './styles/base.css';

// Antes de desenhar, para não piscar no tema errado.
applyTheme(savedTheme());
const root = document.getElementById('root');
if (root) createRoot(root).render(<StrictMode><App /></StrictMode>);
