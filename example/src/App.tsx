import { Platform } from "nitro-ui-core"
import { createBottomTabNavigator, NavigationContainer, type TabBarIcon, type TabBarSymbol } from "nitro-ui-navigation"
import benchmark from "./icons/benchmark.svg"
import chat from "./icons/chat.svg"
import feed from "./icons/feed.svg"
import photos from "./icons/photos.svg"
import shop from "./icons/shop.svg"
import { Benchmark } from "./screens/Benchmark"
import { Chat } from "./screens/Chat"
import { Feed } from "./screens/Feed"
import { Photos } from "./screens/Photos"
import { Shop } from "./screens/Shop"

const Tab = createBottomTabNavigator()

/** An SF Symbol on iOS, and on Android, which has none, an image. */
function icon(symbol: TabBarSymbol["sfSymbol"], image: TabBarIcon): TabBarIcon {
  return Platform.select({ ios: { sfSymbol: symbol }, android: image })
}

/** Four screens an app has, written in JSX, and a benchmark of them, laid out by whichever engine app.json names. */
export function App() {
  return (
    <NavigationContainer>
      <Tab.Navigator>
        <Tab.Screen name="Feed" component={Feed} options={{ tabBarIcon: icon("text.bubble", feed) }} />
        <Tab.Screen name="Chat" component={Chat} options={{ tabBarIcon: icon("message", chat) }} />
        <Tab.Screen name="Shop" component={Shop} options={{ tabBarIcon: icon("bag", shop) }} />
        <Tab.Screen name="Photos" component={Photos} options={{ tabBarIcon: icon("photo.on.rectangle", photos) }} />
        <Tab.Screen name="Benchmark" component={Benchmark} options={{ tabBarIcon: icon("speedometer", benchmark) }} />
      </Tab.Navigator>
    </NavigationContainer>
  )
}
