import type { ReactNode } from 'react'
import {
  Content,
  Header,
  HeaderGlobalBar,
  HeaderName,
  SideNav,
  SideNavItems,
  SideNavLink,
} from '@carbon/react'

import { ThemeSwitch } from './ThemeSwitch'

export function AppShell({ children }: { children?: ReactNode }) {
  return (
    <>
      <Header aria-label="Tytus">
        <HeaderName href="/" prefix="">
          Tytus
        </HeaderName>
        <HeaderGlobalBar>
          <ThemeSwitch />
        </HeaderGlobalBar>
      </Header>
      <SideNav
        aria-label="Side navigation"
        expanded
        isFixedNav
        isChildOfHeader={false}
      >
        <SideNavItems>
          <SideNavLink href="/" isActive>
            Dashboard
          </SideNavLink>
          <SideNavLink href="#">Projects</SideNavLink>
          <SideNavLink href="#">Reports</SideNavLink>
          <SideNavLink href="#">Settings</SideNavLink>
        </SideNavItems>
      </SideNav>
      <Content id="main-content">{children}</Content>
    </>
  )
}
