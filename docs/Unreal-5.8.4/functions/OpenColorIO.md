# OpenColorIO

[Все модули](README.md)

## `` OpenColorIOBlueprintLibrary:ApplyColorSpaceTransform ``

Применяет проход отрисовки преобразования цвета, описанный в настройках

@param WorldContextObject Мир, из которого фактически берётся уровень функции шейдера, необходимый для отрисовки
@param ConversionSettings Настройки, описывающие применяемое преобразование цветового пространства
@param InputTexture Текстура в исходном цветовом пространстве
@param OutputRenderTarget RenderTarget, в которой рисуется входная текстура в целевом цветовом пространстве
@return "true", если команда на отрисовку применения этого преобразования поставлена в очередь.

`` /Script/OpenColorIO.OpenColorIOBlueprintLibrary:ApplyColorSpaceTransform ``

## `` OpenColorIOConfiguration:GetConfigurationFile ``

Получить путь к файлу конфигурации.

`` /Script/OpenColorIO.OpenColorIOConfiguration:GetConfigurationFile ``

## `` OpenColorIOConfiguration:ReloadExistingColorspaces ``

Перезагружает цветовые пространства и соответствующие шейдеры, если они ещё не загружены.

`` /Script/OpenColorIO.OpenColorIOConfiguration:ReloadExistingColorspaces ``

## `` OpenColorIOConfiguration:SetConfigurationFile ``

Установить путь к файлу конфигурации.

`` /Script/OpenColorIO.OpenColorIOConfiguration:SetConfigurationFile ``

## `` OpenColorIODisplayExtensionWrapper:CreateInGameOpenColorIODisplayExtension ``

Создаёт экземпляр этого объекта, настроенный для использования в игре с заданной конфигурацией OCIO.

`` /Script/OpenColorIO.OpenColorIODisplayExtensionWrapper:CreateInGameOpenColorIODisplayExtension ``

## `` OpenColorIODisplayExtensionWrapper:CreateOpenColorIODisplayExtension ``

Создаёт экземпляр этого объекта, настроенный с заданными аргументами (конфигурацией OCIO и функцией активации).

`` /Script/OpenColorIO.OpenColorIODisplayExtensionWrapper:CreateOpenColorIODisplayExtension ``

## `` OpenColorIODisplayExtensionWrapper:GetOpenColorIOConfiguration ``

Получает конфигурацию OCIO расширения экрана.

`` /Script/OpenColorIO.OpenColorIODisplayExtensionWrapper:GetOpenColorIOConfiguration ``

## `` OpenColorIODisplayExtensionWrapper:RemoveSceneExtension ``

Удаляет расширение

`` /Script/OpenColorIO.OpenColorIODisplayExtensionWrapper:RemoveSceneExtension ``

## `` OpenColorIODisplayExtensionWrapper:SetOpenColorIOConfiguration ``

Устанавливает конфигурацию OCIO расширения экрана.

`` /Script/OpenColorIO.OpenColorIODisplayExtensionWrapper:SetOpenColorIOConfiguration ``

## `` OpenColorIODisplayExtensionWrapper:SetSceneExtensionIsActiveFunction ``

Задаёт единую функцию активации. Удаляет все остальные.

`` /Script/OpenColorIO.OpenColorIODisplayExtensionWrapper:SetSceneExtensionIsActiveFunction ``

## `` OpenColorIODisplayExtensionWrapper:SetSceneExtensionIsActiveFunctions ``

Задаёт массив функций активации. Удаляет все остальные.

`` /Script/OpenColorIO.OpenColorIODisplayExtensionWrapper:SetSceneExtensionIsActiveFunctions ``

