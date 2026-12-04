<script setup lang="ts">
import type { NavigationMenuItem } from "@nuxt/ui";

const { $api } = useNuxtApp();

const items: NavigationMenuItem[] = [
  { label: "Categories", icon: "i-lucide-folder", to: "/admin/categories" },
  { label: "Slideshow", icon: "i-lucide-images", to: "/admin/slideshow" },
];

async function logout() {
  await $api("/logout", { method: "POST" });
  await navigateTo("/admin");
}
</script>

<template>
  <UDashboardGroup>
    <UDashboardSidebar>
      <template #header>
        <span class="font-semibold">Dan San Souci</span>
      </template>

      <UNavigationMenu :items="items" orientation="vertical" />

      <template #footer>
        <UButton
          label="Log out"
          icon="i-lucide-log-out"
          color="neutral"
          variant="ghost"
          block
          loading-auto
          @click="logout"
        />
      </template>
    </UDashboardSidebar>

    <slot />
  </UDashboardGroup>
</template>
