<script setup lang="ts">
import type { DropdownMenuItem, NavigationMenuItem } from "@nuxt/ui";

const { $api } = useNuxtApp();

const items: NavigationMenuItem[] = [
  { label: "Categories", icon: "i-lucide-folder", to: "/admin/categories" },
  { label: "Slideshow", icon: "i-lucide-images", to: "/admin/slideshow" },
];

const userItems: DropdownMenuItem[] = [
  { label: "Log out", icon: "i-lucide-log-out", onSelect: logout },
];

async function logout() {
  await $api("/logout", { method: "POST" });
  await navigateTo("/admin");
}
</script>

<template>
  <UDashboardGroup>
    <UDashboardSidebar
      class="bg-elevated/25"
      :ui="{ footer: 'lg:border-t lg:border-default' }"
    >
      <template #header>
        <UButton
          label="Dan SanSouci Dashboard"
          :avatar="{ icon: 'i-lucide-palette', color: 'primary' }"
          color="neutral"
          variant="ghost"
          to="/admin/categories"
          class="py-2"
        />
      </template>

      <UNavigationMenu :items="items" orientation="vertical" />

      <template #footer>
        <UDropdownMenu
          :items="userItems"
          :content="{ align: 'center', collisionPadding: 12 }"
          :ui="{ content: 'w-(--reka-dropdown-menu-trigger-width)' }"
        >
          <UButton
            label="Admin"
            :avatar="{ icon: 'i-lucide-user' }"
            trailing-icon="i-lucide-chevrons-up-down"
            color="neutral"
            variant="ghost"
            block
            class="data-[state=open]:bg-elevated"
            :ui="{ trailingIcon: 'text-dimmed' }"
          />
        </UDropdownMenu>
      </template>
    </UDashboardSidebar>

    <slot />
  </UDashboardGroup>
</template>
