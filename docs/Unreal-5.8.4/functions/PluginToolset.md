# PluginToolset

[Все модули](README.md)

## `` PluginToolset:AddPluginDependency ``

Добавляет запись зависимости в массив Plugins плагина в его файле .uplugin.
Не выполняет никаких действий, если зависимость с таким именем уже существует с совпадающими настройками.
Плагин-зависимость не обязательно должен быть сейчас обнаружен.
@param PluginName Название изменяемого плагина.
@param DependencyName Название плагина, который нужно добавить как зависимость.
@param bOptional Является ли зависимость необязательной.
@param bEnabled Должна ли зависимость быть включена.

`` /Script/PluginToolset.PluginToolset:AddPluginDependency ``

## `` PluginToolset:CreatePlugin ``

Создаёт новый плагин из шаблона и загружает его в редактор.
Используйте GetPluginTemplateDescriptions, чтобы получить допустимое значение TemplateInfo.
@param PluginName Название нового плагина.
@param RelativePluginLocation Родительский каталог для нового плагина относительно расположения шаблона по умолчанию.
    Это поле должно быть пустым, если не нужно указать подкаталог.
@param bPlaceInEngine Использовать каталог Engine Plugins вместо каталога Game Plugins.
    Только некоторые шаблоны можно размещать в Engine. См. bCanBePlacedInEngine в TemplateInfo.
    Это значение должно быть false, если пользователь явно не запросил иное.
@param TemplateInfo Шаблон плагина, из которого нужно создать плагин.
@param Description Описание нового плагина.
@return Имя файла дескриптора созданного плагина. При ошибке остаётся пустым.

`` /Script/PluginToolset.PluginToolset:CreatePlugin ``

## `` PluginToolset:GetPluginDependencies ``

Возвращает записи зависимостей из массива Plugins плагина в его файле .uplugin.
@param PluginName Название плагина.
@return Массив записей зависимостей, объявленных в файле .uplugin плагина.

`` /Script/PluginToolset.PluginToolset:GetPluginDependencies ``

## `` PluginToolset:GetPluginDependents ``

Возвращает названия всех обнаруженных плагинов, которые объявляют зависимость от указанного плагина.
@param PluginName Название плагина, который нужно искать как цель зависимости.
@return Отсортированный массив названий плагинов, в массиве Plugins которых указан данный плагин.

`` /Script/PluginToolset.PluginToolset:GetPluginDependents ``

## `` PluginToolset:GetPluginDescriptor ``

Получает редактируемые поля дескриптора для обнаруженного плагина.
@param PluginName Название плагина.
@return Текущие редактируемые поля дескриптора плагина.

`` /Script/PluginToolset.PluginToolset:GetPluginDescriptor ``

## `` PluginToolset:GetPluginForAsset ``

Возвращает название включённого плагина, точка монтирования контента которого содержит заданный путь к ресурсу.
Принимает полные пути к ресурсам или префиксы точек монтирования (например, /PluginName/ or /Game/Path/To/Asset).
@param AssetPath Путь к ресурсу или точке монтирования для поиска.
@return Название плагина, которому принадлежит ресурс.

`` /Script/PluginToolset.PluginToolset:GetPluginForAsset ``

## `` PluginToolset:GetPluginInfo ``

Получает метаданные обнаруженного плагина, включая описание, версию, базовый каталог,
каталог контента, путь к дескриптору и смонтированный путь к ресурсу.
@param PluginName Название плагина.
@return Метаданные плагина.

`` /Script/PluginToolset.PluginToolset:GetPluginInfo ``

## `` PluginToolset:GetPluginTemplateDescriptions ``

Возвращает список доступных шаблонов плагинов. Передайте один из результатов в CreatePlugin,
чтобы создать новый плагин из этого шаблона.
@return Массив доступных дескрипторов шаблонов плагинов.

`` /Script/PluginToolset.PluginToolset:GetPluginTemplateDescriptions ``

## `` PluginToolset:IsEnabled ``

Проверяет, включён ли обнаруженный плагин в настоящее время.
@param PluginName Название плагина.
@return True, если плагин включён; false, если он отключён.

`` /Script/PluginToolset.PluginToolset:IsEnabled ``

## `` PluginToolset:IsPluginCreationAllowed ``

Проверяет, разрешают ли настройки редактора создавать плагины из браузера плагинов.
@return True, если создание плагинов разрешено; false, если оно отключено в настройках редактора.

`` /Script/PluginToolset.PluginToolset:IsPluginCreationAllowed ``

## `` PluginToolset:IsPluginModificationAllowed ``

Проверяет, разрешают ли настройки редактора изменять плагины из браузера плагинов.
@return True, если изменение плагинов разрешено; false, если оно отключено в настройках редактора.

`` /Script/PluginToolset.PluginToolset:IsPluginModificationAllowed ``

## `` PluginToolset:ListDiscoveredPlugins ``

Перечисляет названия всех обнаруженных плагинов (как включённых, так и отключённых), отсортированные по алфавиту.
@return Отсортированный массив названий обнаруженных плагинов.

`` /Script/PluginToolset.PluginToolset:ListDiscoveredPlugins ``

## `` PluginToolset:ListEnabledPlugins ``

Перечисляет названия всех включённых плагинов, отсортированные по алфавиту.
@return Отсортированный массив названий включённых плагинов.

`` /Script/PluginToolset.PluginToolset:ListEnabledPlugins ``

## `` PluginToolset:RemovePluginDependency ``

Удаляет запись зависимости из массива Plugins плагина в его файле .uplugin.
@param PluginName Название изменяемого плагина.
@param DependencyName Название удаляемой зависимости.

`` /Script/PluginToolset.PluginToolset:RemovePluginDependency ``

## `` PluginToolset:SetPluginEnabled ``

Включает или отключает плагин в конфигурации проекта. Изменение вступит в силу при следующем перезапуске редактора.
@param PluginName Название плагина.
@param bEnabled True — включить, false — отключить.

`` /Script/PluginToolset.PluginToolset:SetPluginEnabled ``

## `` PluginToolset:UpdatePluginDescriptor ``

Обновляет поля дескриптора плагина и записывает их в его файл .uplugin.
Извлекает файл через систему контроля версий, если она включена.
Не выполняет никаких действий, если сериализованный дескриптор не изменился (файл не затрагивается).
@param PluginName Название обновляемого плагина.
@param NewDescriptor Новые значения полей дескриптора, которые нужно применить.

`` /Script/PluginToolset.PluginToolset:UpdatePluginDescriptor ``

## `` PluginToolset:ValidateNewPluginNameAndLocation ``

Проверяет, допустимы ли PluginName и RelativePluginLocation для нового плагина.
@param PluginName Предлагаемое название плагина.
@param RelativePluginLocation Родительский каталог для нового плагина относительно расположения шаблона по умолчанию.
    Это поле должно быть пустым, если не нужно указать подкаталог.
@param bPlaceInEngine Использовать каталог Engine Plugins вместо каталога Game Plugins.
    Только некоторые шаблоны можно размещать в Engine. См. bCanBePlacedInEngine в TemplateInfo.
    Это значение должно быть false, если пользователь явно не запросил иное.
@param TemplateInfo Шаблон плагина, на основе которого можно создать плагин.
@return True, если имя и расположение допустимы.

`` /Script/PluginToolset.PluginToolset:ValidateNewPluginNameAndLocation ``

