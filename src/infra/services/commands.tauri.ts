import { getCurrentWindow } from '@tauri-apps/api/window';

const appWindow = getCurrentWindow();

export class NativeCommands {
	static Minimizar = async () => {
		await appWindow.minimize();
	};
	static FullScreen = async () => {
		await appWindow.toggleMaximize();
	};
   static CloseWindow = async () => {
		await appWindow.close();
	};
}
