import { describe, it, expect, vi, beforeEach } from 'vitest';
import { screen, fireEvent, waitFor } from '@testing-library/react';
import RegisterPage from '../RegisterPage';
import { renderWithProviders } from '../../test-utils';

// Mock API function
const mockRegister = vi.fn();

vi.mock('../../api/auth', () => ({
  register: (...args: unknown[]) => mockRegister(...args),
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

describe('RegisterPage', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('renders registration form correctly', () => {
    renderWithProviders(<RegisterPage />);

    // Check for header text
    const registerTexts = screen.getAllByText(/注册/i);
    expect(registerTexts.length).toBeGreaterThan(0);

    expect(screen.getByLabelText(/用户名/i)).toBeInTheDocument();
    expect(screen.getByPlaceholderText(/用户名/i)).toBeInTheDocument();
    expect(screen.getByLabelText(/邮箱/i)).toBeInTheDocument();
    expect(screen.getByPlaceholderText(/邮箱/i)).toBeInTheDocument();
    expect(screen.getByLabelText(/密码/i)).toBeInTheDocument();
    expect(screen.getByPlaceholderText(/密码/i)).toBeInTheDocument();
  });

  it('shows validation error for short username', async () => {
    renderWithProviders(<RegisterPage />);

    const usernameInput = screen.getByLabelText(/用户名/i);
    const registerForm = usernameInput.closest('form');

    if (registerForm) {
      fireEvent.change(usernameInput, { target: { value: 'ab' } });
      fireEvent.submit(registerForm);
    }

    await waitFor(() => {
      expect(screen.getByText(/用户名长度需在 3 到 50 个字符之间/i)).toBeInTheDocument();
    });
  });

  it('shows validation error for invalid email', async () => {
    renderWithProviders(<RegisterPage />);

    const usernameInput = screen.getByLabelText(/用户名/i);
    const emailInput = screen.getByLabelText(/邮箱/i);
    const passwordInput = screen.getByLabelText(/密码/i);
    const registerForm = emailInput.closest('form');

    if (registerForm) {
      // Fill the other fields validly: validation runs username first,
      // so an empty username would fail before the email check is reached.
      fireEvent.change(usernameInput, { target: { value: 'testuser' } });
      fireEvent.change(emailInput, { target: { value: 'invalid-email' } });
      fireEvent.change(passwordInput, { target: { value: 'password123' } });
      fireEvent.submit(registerForm);
    }

    await waitFor(() => {
      expect(screen.getByText(/请输入有效的邮箱地址/i)).toBeInTheDocument();
    });
  });

  it('shows validation error for short password', async () => {
    renderWithProviders(<RegisterPage />);

    const usernameInput = screen.getByLabelText(/用户名/i);
    const emailInput = screen.getByLabelText(/邮箱/i);
    const passwordInput = screen.getByLabelText(/密码/i);
    const registerForm = passwordInput.closest('form');

    if (registerForm) {
      // Fill the other fields validly: validation runs username, then
      // email, then password.
      fireEvent.change(usernameInput, { target: { value: 'testuser' } });
      fireEvent.change(emailInput, { target: { value: 'test@example.com' } });
      fireEvent.change(passwordInput, { target: { value: '123' } });
      fireEvent.submit(registerForm);
    }

    await waitFor(() => {
      expect(screen.getByText(/密码长度不能少于 6 个字符/i)).toBeInTheDocument();
    });
  });

  it('handles registration successfully', async () => {
    mockRegister.mockResolvedValue({
      token: 'test-token',
      user_id: '123',
      username: 'testuser',
    });

    renderWithProviders(<RegisterPage />);

    const usernameInput = screen.getByLabelText(/用户名/i);
    const emailInput = screen.getByLabelText(/邮箱/i);
    const passwordInput = screen.getByLabelText(/密码/i);
    const registerForm = usernameInput.closest('form');

    fireEvent.change(usernameInput, { target: { value: 'testuser' } });
    fireEvent.change(emailInput, { target: { value: 'test@example.com' } });
    fireEvent.change(passwordInput, { target: { value: 'password123' } });

    if (registerForm) {
      fireEvent.submit(registerForm);
    }

    await waitFor(() => {
      expect(mockRegister).toHaveBeenCalledWith({
        username: 'testuser',
        email: 'test@example.com',
        password: 'password123',
      });
      expect(localStorageMock.setItem).toHaveBeenCalledWith(
        'token',
        expect.any(String)
      );
      expect(localStorageMock.setItem).toHaveBeenCalledWith(
        'user',
        expect.any(String)
      );
      expect(navigateMock).toHaveBeenCalledWith('/');
    });
  });

  it('handles registration error', async () => {
    mockRegister.mockRejectedValue(
      new Error('Username already exists')
    );

    renderWithProviders(<RegisterPage />);

    const usernameInput = screen.getByLabelText(/用户名/i);
    const emailInput = screen.getByLabelText(/邮箱/i);
    const passwordInput = screen.getByLabelText(/密码/i);
    const registerForm = usernameInput.closest('form');

    fireEvent.change(usernameInput, { target: { value: 'existinguser' } });
    fireEvent.change(emailInput, { target: { value: 'test@example.com' } });
    fireEvent.change(passwordInput, { target: { value: 'password123' } });

    if (registerForm) {
      fireEvent.submit(registerForm);
    }

    await waitFor(() => {
      expect(screen.getByText(/注册失败/i)).toBeInTheDocument();
    });
  });

  it('navigates to login page when clicking login link', () => {
    renderWithProviders(<RegisterPage />);

    // The hint text is "已有账号？" (t.auth.alreadyHaveAccount); the link
    // itself just says "登录". The Navbar has a login link too, so check
    // that one of them points at /login.
    expect(screen.getByText(/已有账号/i)).toBeInTheDocument();
    const loginLinks = screen.getAllByRole('link', { name: '登录' });
    expect(loginLinks.some((l) => l.getAttribute('href') === '/login')).toBe(true);
  });

  it('shows loading state during registration', async () => {
    mockRegister.mockReturnValue(new Promise(() => {}));

    renderWithProviders(<RegisterPage />);

    const usernameInput = screen.getByLabelText(/用户名/i);
    const emailInput = screen.getByLabelText(/邮箱/i);
    const passwordInput = screen.getByLabelText(/密码/i);
    const registerForm = usernameInput.closest('form');

    fireEvent.change(usernameInput, { target: { value: 'testuser' } });
    fireEvent.change(emailInput, { target: { value: 'test@example.com' } });
    fireEvent.change(passwordInput, { target: { value: 'password123' } });

    if (registerForm) {
      fireEvent.submit(registerForm);
    }

    await waitFor(() => {
      expect(screen.getByText(/加载中/i)).toBeInTheDocument();
    });
  });
});
