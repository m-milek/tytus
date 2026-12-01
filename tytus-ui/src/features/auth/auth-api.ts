import { ApiError, sendRequest } from '@/lib/api-client'

async function isNodeSetUp(): Promise<boolean> {
  const response = await sendRequest('GET', '/setup')
  const setupStatus = (await response.json()) as { is_set_up: boolean }
  return setupStatus.is_set_up
}

async function hasSession(): Promise<boolean> {
  try {
    await sendRequest('GET', '/session')
    return true
  } catch (error) {
    if (error instanceof ApiError && error.status === 401) {
      return false
    }
    throw error
  }
}

async function setUpNode(name: string, passphrase: string) {
  await sendRequest('POST', '/setup', { name, passphrase })
}

async function logIn(passphrase: string) {
  await sendRequest('POST', '/login', { passphrase })
}

async function logOut() {
  await sendRequest('POST', '/logout')
}

async function changePassphrase(oldPassphrase: string, newPassphrase: string) {
  await sendRequest('PUT', '/passphrase', {
    old_passphrase: oldPassphrase,
    new_passphrase: newPassphrase,
  })
}

export const AuthApi = {
  isNodeSetUp,
  hasSession,
  setUpNode,
  logIn,
  logOut,
  changePassphrase,
}
