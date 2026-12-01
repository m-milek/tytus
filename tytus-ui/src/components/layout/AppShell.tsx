import type { ReactNode } from 'react'
import {
  Content,
  Header,
  HeaderGlobalAction,
  HeaderGlobalBar,
  HeaderName,
  SideNav,
  SideNavItems,
  SideNavLink,
} from '@carbon/react'
import { Dashboard, Logout, Settings } from '@carbon/icons-react'
import { Link, useNavigate } from '@tanstack/react-router'

import { AuthApi } from '@/features/auth/auth-api'
import { ThemeSwitch } from './ThemeSwitch'
import './AppShell.scss'

export function AppShell({
  children,
  isLoggedIn = false,
}: {
  children?: ReactNode
  isLoggedIn?: boolean
}) {
  const navigate = useNavigate()

  async function handleLogOut() {
    await AuthApi.logOut()
    await navigate({ to: '/login' })
  }

  return (
    <>
      <Header aria-label="Tytus">
        <HeaderName as={Link} to="/" prefix="">
          Tytus
        </HeaderName>
        <HeaderGlobalBar>
          <ThemeSwitch />
          {isLoggedIn && (
            <HeaderGlobalAction
              aria-label="Log out"
              tooltipAlignment="end"
              onClick={handleLogOut}
            >
              <Logout size={20} />
            </HeaderGlobalAction>
          )}
        </HeaderGlobalBar>
      </Header>
      {isLoggedIn && (
        <SideNav
          aria-label="Side navigation"
          expanded
          isFixedNav
          isChildOfHeader={false}
        >
          <SideNavItems>
            <SideNavLink as={Link} to="/" renderIcon={Dashboard}>
              Dashboard
            </SideNavLink>
            <SideNavLink as={Link} to="/settings" renderIcon={Settings}>
              Settings
            </SideNavLink>
          </SideNavItems>
        </SideNav>
      )}
      <Content
        id="main-content"
        className={isLoggedIn ? 'app-content--with-side-nav' : undefined}
      >
        {children}
      </Content>
    </>
  )
}
