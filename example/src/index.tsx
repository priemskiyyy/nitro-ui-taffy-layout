import { registerApp } from 'nitro-ui-renderer'
import { App } from './App'
import { installTiming } from './timing'

installTiming()

registerApp(App)
