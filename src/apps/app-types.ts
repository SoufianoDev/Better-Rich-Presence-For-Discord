export interface AppDefinition {
  id: string;
  name: string;
  executables: string[];
  linux_executables?: string[];
  client_id: string;
  category: string;
  icon_url?: string;
}
