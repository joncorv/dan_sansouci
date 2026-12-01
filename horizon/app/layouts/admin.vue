<script setup lang="ts">
import type { NavigationMenuItem } from "@nuxt/ui";

const items: NavigationMenuItem[] = [
  { label: "Categories", icon: "i-lucide-folder", to: "/admin/categories" },
  { label: "Slideshow", icon: "i-lucide-images", to: "/admin/slideshow" },
];
</script>

<template>
  <UDashboardGroup>
    <UDashboardSidebar>
      <template #header>
        <span class="font-semibold">Dan San Souci</span>
      </template>

      <UNavigationMenu :items="items" orientation="vertical" />
    </UDashboardSidebar>

    <slot />
  </UDashboardGroup>
</template>
