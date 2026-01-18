import { Link, useLocation } from "react-router-dom";
import { CoinsIcon, LayersIcon } from "lucide-react";

import {
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarGroupLabel,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarRail,
} from "@/components/ui/sidebar";

const navItems = [
  {
    label: "Pools",
    to: "/pools",
    icon: LayersIcon,
    isActive: (path: string) => path.startsWith("/pools"),
  },
  {
    label: "Assets",
    to: "/assets",
    icon: CoinsIcon,
    isActive: (path: string) => path.startsWith("/assets"),
  },
];

function AppSidebar() {
  const { pathname } = useLocation();

  return (
    <Sidebar variant="inset">
      <SidebarContent>
        <SidebarGroup>
          <SidebarGroupLabel>Portfolio</SidebarGroupLabel>
          <SidebarMenu>
            {navItems.map((item) => (
              <SidebarMenuItem key={item.to}>
                <SidebarMenuButton asChild isActive={item.isActive(pathname)}>
                  <Link to={item.to}>
                    <item.icon />
                    <span>{item.label}</span>
                  </Link>
                </SidebarMenuButton>
              </SidebarMenuItem>
            ))}
          </SidebarMenu>
        </SidebarGroup>
        <SidebarRail />
      </SidebarContent>
    </Sidebar>
  );
}

export default AppSidebar;
