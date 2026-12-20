# GameFeaturesToolset

[Все модули](README.md)

## `` GameFeaturesToolset:GetGameFeatureState ``

Определяет текущее состояние плагина Game Feature.
@param PluginName Название плагина Game Feature.
@return Возвращает упрощённое перечисление состояний. Вызывает ошибку, если подсистема недоступна
        или плагин не найден.

`` /Script/GameFeaturesToolset.GameFeaturesToolset:GetGameFeatureState ``

## `` GameFeaturesToolset:IsGameFeatureActive ``

Проверяет, активен ли плагин Game Feature. Вызывает ошибку, если подсистема недоступна
или плагин не найден.
Используйте GetGameFeatureState, если вам нужно текущее состояние, когда плагин не активен.
@param PluginName Название плагина Game Feature.
@return Возвращает true, если плагин Game Feature активен.

`` /Script/GameFeaturesToolset.GameFeaturesToolset:IsGameFeatureActive ``

## `` GameFeaturesToolset:IsGameFeaturePlugin ``

Возвращает true, если плагин является плагином Game Feature. Выдаст ошибку, если менеджер плагинов
не сможет найти плагин с таким названием.
@param PluginName Название плагина
@return Возвращает true, если плагин является плагином Game Feature

`` /Script/GameFeaturesToolset.GameFeaturesToolset:IsGameFeaturePlugin ``

## `` GameFeaturesToolset:ListDiscoveredGameFeaturePlugins ``

Перечисляет все обнаруженные плагины Game Feature, отсортированные по названию. Сюда входят включённые и отключённые
плагины. Только включённые плагины известны системе Game Feature, помимо определения того, является ли
плагин плагином Game Feature.
Используйте набор инструментов плагинов для выполнения общих задач по включению/отключению плагинов.
@return Возвращает отсортированные названия всех обнаруженных плагинов Game Feature.

`` /Script/GameFeaturesToolset.GameFeaturesToolset:ListDiscoveredGameFeaturePlugins ``

## `` GameFeaturesToolset:ListEnabledGameFeaturePlugins ``

Перечисляет все включённые плагины Game Feature, отсортированные по названию. Включённые плагины — это единственные плагины,
которые известны системе Game Feature, помимо определения того, является ли плагин плагином Game Feature.
Используйте набор инструментов плагинов для выполнения общих задач по включению/отключению плагинов.
@return Возвращает отсортированные названия всех включённых плагинов Game Feature.

`` /Script/GameFeaturesToolset.GameFeaturesToolset:ListEnabledGameFeaturePlugins ``

## `` GameFeaturesToolset:RequestActivateGameFeature ``

Запрашивает активацию плагина Game Feature.
Возвращает true, если запрос на активацию успешно отправлен. Фактическая активация
происходит асинхронно — опрашивайте GetGameFeatureState() или IsGameFeatureActive()
для подтверждения завершения. Вызывает ошибку, если подсистема недоступна
или плагин не найден.
@param PluginName Название GFP.
@return Возвращает true, если запрос был отправлен.

`` /Script/GameFeaturesToolset.GameFeaturesToolset:RequestActivateGameFeature ``

## `` GameFeaturesToolset:RequestDeactivateGameFeature ``

Запрашивает деактивацию плагина Game Feature.
Возвращает true, если запрос на деактивацию успешно отправлен. Фактическая деактивация
происходит асинхронно — опрашивайте GetGameFeatureState() для подтверждения завершения.
Вызывает ошибку, если подсистема недоступна или плагин не найден.
@param PluginName Название GFP.
@return Возвращает true, если запрос был отправлен.

`` /Script/GameFeaturesToolset.GameFeaturesToolset:RequestDeactivateGameFeature ``

