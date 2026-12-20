# AutomationUtils

[Все модули](README.md)

## `` AutomationUtilsBlueprintLibrary:AddAutomationMountPoint ``

Регистрирует виртуальную точку монтирования с корневым каталогом в FPaths::AutomationTransientDir().
После завершения вызвать RemoveAutomationMountPoint для отмены регистрации.
@param RootPath  Виртуальный корневой путь.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RootPath `` | `` FString `` | — | `` /Automation/ `` |

`` /Script/AutomationUtils.AutomationUtilsBlueprintLibrary:AddAutomationMountPoint ``

## `` AutomationUtilsBlueprintLibrary:FinishAllAssetCompilation ``

Блокирует игровой поток, пока не завершится вся выполняющаяся компиляция ресурсов и
поток отрисовки не обработает последующие команды, которые
отправили рабочие потоки компиляции. Используйте это при завершении теста перед удалением ресурсов, компиляция шейдеров которых
может ещё выполняться; иначе сборщик мусора может уничтожить FMaterial
в середине компиляции и вызвать assert ~FMaterial\'s RenderingThreadCompilingShaderMapId == 0.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/AutomationUtils.AutomationUtilsBlueprintLibrary:FinishAllAssetCompilation ``

## `` AutomationUtilsBlueprintLibrary:RemoveAutomationMountPoint ``

Отменяет регистрацию точки монтирования, ранее зарегистрированной через AddAutomationMountPoint.
@param RootPath Виртуальный корневой путь.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RootPath `` | `` FString `` | — | `` /Automation/ `` |

`` /Script/AutomationUtils.AutomationUtilsBlueprintLibrary:RemoveAutomationMountPoint ``

## `` AutomationUtilsBlueprintLibrary:TakeGameplayAutomationScreenshot ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ScreenshotName `` | `` FString `` | const | — |
| `` MaxGlobalError `` | `` float `` | — | `` 0.020000 `` |
| `` MaxLocalError `` | `` float `` | — | `` 0.120000 `` |
| `` MapNameOverride `` | `` FString `` | — | — |

`` /Script/AutomationUtils.AutomationUtilsBlueprintLibrary:TakeGameplayAutomationScreenshot ``

