import { describe, it, expect, vi, beforeEach } from 'vitest';
import { screen, fireEvent, waitFor } from '@testing-library/react';
import LoginPage from '../LoginPage';
import { renderWithProviders } from '../../test-utils';

// Mock API function
const mockLogin = vi.fn();

vi.mock('../../api/auth', () => ({
  login: (...args: unknown[]) => mockLogin(...args),
}));

// Mock Router
const navigateMock = vi.fn();
vi.mock('react-router-dom', async () => {
  const actual = await vi.importActual('react-router-dom');
  return {
    ...actual,
    useNavigate: () => navigateMock,
  };
});

// Mock localStorage
const localStorageMock = {
  getItem: vi.fn(),
  setItem: vi.fn(),
  removeItem: vi.fn(),
  clear: vi.fn(),
};
global.localStorage = localStorageMock as Storage;

describe('LoginPage', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('renders login form correctly', () => {
    renderWithProviders(<LoginPage />);

    // Get all login text elements and check if at least one is in the header
    const loginTexts = screen.getAllByText(/登录/i);
    expect(loginTexts.length).toBeGreaterThan(0);

    expect(screen.getByLabelText(/用户名/i)).toBeInTheDocument();
    expect(screen.getByPlaceholderText(/用户名/i)).toBeInTheDocument();
    expect(screen.getByLabelText(/密码/i)).toBeInTheDocument();
    expect(screen.getByPlaceholderText(/密码/i)).toBeInTheDocument();
  });

  it('handles login successfully', async () => {
    mockLogin.mockResolvedValue({
      token: 'test-token',
      user_id: '123',
      username: 'testuser',
    });

    renderWithProviders(<LoginPage />);

    const usernameInput = screen.getByLabelText(/用户名/i);
    const passwordInput = screen.getByLabelText(/密码/i);
    const loginForm = usernameInput.closest('form');

    fireEvent.change(usernameInput, { target: { value: 'testuser' } });
    fireEvent.change(passwordInput, { target: { value: 'password123' } });

    if (loginForm) {
      fireEvent.submit(loginForm);
    }

    await waitFor(() => {
      expect(mockLogin).toHaveBeenCalledWith({
        username: 'testuser',
        password: 'password123',
      });
      expect(localStorageMock.setItem).toHaveBeenCalledWith(
        'token',
        'test-token'
      );
      expect(localStorageMock.setItem).toHaveBeenCalledWith(
        'user',
        expect.any(String)
      );
      expect(navigateMock).toHaveBeenCalledWith('/');
    });
  });

  it('handles login error', async () => {
    mockLogin.mockRejectedValue({
      response: {
        data: {
          error: 'Invalid credentials'
        }
      }
    });

    renderWithProviders(<LoginPage />);

    const usernameInput = screen.getByLabelText(/用户名/i);
    const passwordInput = screen.getByLabelText(/密码/i);
    const loginForm = usernameInput.closest('form');

    fireEvent.change(usernameInput, { target: { value: 'testuser' } });
    fireEvent.change(passwordInput, { target: { value: 'wrongpassword' } });

    if (loginForm) {
      fireEvent.submit(loginForm);
    }

    await waitFor(() => {
      // The server's error message is shown as-is, not the generic
      // loginFailed copy (that only appears when there is no server message).
      expect(screen.getByText('Invalid credentials')).toBeInTheDocument();
    });
  });

  it('navigates to register page when clicking register link', () => {
    renderWithProviders(<LoginPage />);

    // The form link text is just "注册" (t.common.register); the Navbar has
    // one too, so check that one of them points at /register.
    const registerLinks = screen.getAllByRole('link', { name: '注册' });
    expect(registerLinks.some((l) => l.getAttribute('href') === '/register')).toBe(true);
  });

  it('shows loading state during login', async () => {
    mockLogin.mockReturnValue(new Promise(() => {}));

    renderWithProviders(<LoginPage />);

    const usernameInput = screen.getByLabelText(/用户名/i);
    const passwordInput = screen.getByLabelText(/密码/i);
    const loginForm = usernameInput.closest('form');

    fireEvent.change(usernameInput, { target: { value: 'testuser' } });
    fireEvent.change(passwordInput, { target: { value: 'password123' } });

    if (loginForm) {
      fireEvent.submit(loginForm);
    }

    await waitFor(() => {
      expect(screen.getByText(/加载中/i)).toBeInTheDocument();
    });
  });

  it('clears error message when user types', async () => {
    mockLogin.mockRejectedValue({
      response: {
        data: {
          error: 'Invalid credentials'
        }
      }
    });

    renderWithProviders(<LoginPage />);

    const usernameInput = screen.getByLabelText(/用户名/i);
    const passwordInput = screen.getByLabelText(/密码/i);
    const loginForm = usernameInput.closest('form');

    fireEvent.change(usernameInput, { target: { value: 'testuser' } });
    fireEvent.change(passwordInput, { target: { value: 'wrongpassword' } });

    if (loginForm) {
      fireEvent.submit(loginForm);
    }

    await waitFor(() => {
      expect(screen.getByText('Invalid credentials')).toBeInTheDocument();
    });

    fireEvent.change(usernameInput, { target: { value: 'newuser' } });

    await waitFor(() => {
      expect(screen.queryByText('Invalid credentials')).not.toBeInTheDocument();
    });
  });
});
