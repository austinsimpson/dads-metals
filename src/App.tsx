import { Navigate, Route, Routes } from "react-router-dom";

import "./App.css";
import AppSidebar from "@/components/app-sidebar";
import { SidebarInset, SidebarProvider } from "@/components/ui/sidebar";
import AssetsIndex from "@/pages/assets";
import PoolDetail from "@/pages/pool-detail";
import PoolsIndex from "@/pages/pools";

function App() {
  return (
    <SidebarProvider defaultOpen={true}>
      <AppSidebar />
      <SidebarInset className="min-h-svh">
        <div className="flex h-full flex-col gap-6 p-6">
          <Routes>
            <Route path="/" element={<Navigate to="/pools" replace />} />
            <Route path="/pools" element={<PoolsIndex />} />
            <Route path="/pools/:id" element={<PoolDetail />} />
            <Route path="/assets" element={<AssetsIndex />} />
          </Routes>
        </div>
      </SidebarInset>
    </SidebarProvider>
  );
}

export default App;
