# LevelEditor

[Все модули](README.md)

## `` LevelEditorContextMenuContext:GetScriptHitProxyElement ``

В метаданных движка назначение этой функции не описано.

Результат — `` FScriptTypedElementHandle ``.

Категория — LevelEditor | Menu.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/LevelEditor.LevelEditorContextMenuContext:GetScriptHitProxyElement ``

## `` LevelEditorSubsystem:BuildLightMaps ``

Построение карт освещения и, опционально, запись отражений.
@param       Quality Одно из значений нумератора LightingBuildQuality. Значение по умолчанию — Quality_Production.
@param       bWithReflectionCaptures После построения карт освещения создавать соответствующие записи отражений.
@return      True, если сборка успешна.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Quality `` | `` TEnumAsByte<ELightingBuildQuality> `` | — | `` Quality_Production `` |
| `` bWithReflectionCaptures `` | `` bool `` | — | `` false `` |

`` /Script/LevelEditor.LevelEditorSubsystem:BuildLightMaps ``

## `` LevelEditorSubsystem:DeleteActorFolder ``

Удаляет папку из структуры уровня.
Не перемещает и не удаляет акторы; удаляет только саму запись папки.
@param FolderPath Путь к удаляемой папке (например, \'Lighting/Spotlights\').
@return True, если папка существовала и была удалена.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FolderPath `` | `` FName `` | — | — |

`` /Script/LevelEditor.LevelEditorSubsystem:DeleteActorFolder ``

## `` LevelEditorSubsystem:EditorGetGameView ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ViewportConfigKey `` | `` FName `` | — | `` None `` |

`` /Script/LevelEditor.LevelEditorSubsystem:EditorGetGameView ``

## `` LevelEditorSubsystem:EditorInvalidateViewports ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/LevelEditor.LevelEditorSubsystem:EditorInvalidateViewports ``

## `` LevelEditorSubsystem:EditorPlaySimulate ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/LevelEditor.LevelEditorSubsystem:EditorPlaySimulate ``

## `` LevelEditorSubsystem:EditorRequestBeginPlay ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/LevelEditor.LevelEditorSubsystem:EditorRequestBeginPlay ``

## `` LevelEditorSubsystem:EditorRequestEndPlay ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/LevelEditor.LevelEditorSubsystem:EditorRequestEndPlay ``

## `` LevelEditorSubsystem:EditorSetGameView ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bGameView `` | `` bool `` | — | — |
| `` ViewportConfigKey `` | `` FName `` | — | `` None `` |

`` /Script/LevelEditor.LevelEditorSubsystem:EditorSetGameView ``

## `` LevelEditorSubsystem:EditorSetViewportRealtime ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInRealtime `` | `` bool `` | — | — |
| `` ViewportConfigKey `` | `` FName `` | — | `` None `` |

`` /Script/LevelEditor.LevelEditorSubsystem:EditorSetViewportRealtime ``

## `` LevelEditorSubsystem:EjectPilotLevelActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ViewportConfigKey `` | `` FName `` | — | `` None `` |

`` /Script/LevelEditor.LevelEditorSubsystem:EjectPilotLevelActor ``

## `` LevelEditorSubsystem:GetActiveViewportConfigKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/LevelEditor.LevelEditorSubsystem:GetActiveViewportConfigKey ``

## `` LevelEditorSubsystem:GetAllowsCinematicControl ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ViewportConfigKey `` | `` FName `` | — | `` None `` |

`` /Script/LevelEditor.LevelEditorSubsystem:GetAllowsCinematicControl ``

## `` LevelEditorSubsystem:GetCurrentLevel ``

Получить текущий уровень, используемый редактором мира.
@return       Текущий уровень

Результат — `` ULevel* ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/LevelEditor.LevelEditorSubsystem:GetCurrentLevel ``

## `` LevelEditorSubsystem:GetExactCameraView ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ViewportConfigKey `` | `` FName `` | — | `` None `` |

`` /Script/LevelEditor.LevelEditorSubsystem:GetExactCameraView ``

## `` LevelEditorSubsystem:GetLevelViewportCameraInfo ``

Получает информацию о положении камеры для заданного окна просмотра редактора уровня.

@param       CameraLocation  (вывод) Текущее местоположение камеры окна просмотра редактора уровня или ноль, если оно не найдено
@param       CameraRotation  (вывод) Текущий поворот камеры окна просмотра редактора уровня или ноль, если он не найден
@param       ViewportConfigKey Окно просмотра, из которого нужно получить данные
@return      Определяет, удалось ли получить положение камеры для окна просмотра редактора уровня

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CameraLocation `` | `` FVector `` | out | — |
| `` CameraRotation `` | `` FRotator `` | out | — |
| `` ViewportConfigKey `` | `` FName `` | — | — |

`` /Script/LevelEditor.LevelEditorSubsystem:GetLevelViewportCameraInfo ``

## `` LevelEditorSubsystem:GetLevelViewportFOV ``

Получает горизонтальное поле зрения для заданного окна просмотра редактора уровней.

@param       FOV                             Поле зрения камеры окна просмотра редактора уровня
@param       ViewportConfigKey       Окно просмотра, из которого нужно получить данные
@return      Определяет, удалось ли получить FOV для окна просмотра редактора уровня

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FOV `` | `` float `` | out | — |
| `` ViewportConfigKey `` | `` FName `` | — | — |

`` /Script/LevelEditor.LevelEditorSubsystem:GetLevelViewportFOV ``

## `` LevelEditorSubsystem:GetPilotLevelActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` AActor* ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ViewportConfigKey `` | `` FName `` | — | `` None `` |

`` /Script/LevelEditor.LevelEditorSubsystem:GetPilotLevelActor ``

## `` LevelEditorSubsystem:GetSelectionSet ``

Получить выборку элементов для текущего мира. Можно использовать его для отслеживания
и внесения изменений в выборку редактора уровней

Результат — `` UTypedElementSelectionSet* ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/LevelEditor.LevelEditorSubsystem:GetSelectionSet ``

## `` LevelEditorSubsystem:GetViewportConfigKeys ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/LevelEditor.LevelEditorSubsystem:GetViewportConfigKeys ``

## `` LevelEditorSubsystem:IsInPlayInEditor ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/LevelEditor.LevelEditorSubsystem:IsInPlayInEditor ``

## `` LevelEditorSubsystem:LoadLevel ``

Закрыть текущий постоянный уровень (без сохранения). Загружает указанный уровень.
@param       AssetPath                               Путь ресурса загружаемого уровня.
             т. е. /Game/MyFolder/MyAsset
@return      True, если операция завершится успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |

`` /Script/LevelEditor.LevelEditorSubsystem:LoadLevel ``

## `` LevelEditorSubsystem:NewLevel ``

Закрыть текущий постоянный уровень (без сохранения). Создать новый пустой уровень и сохранить его. Загрузить новый созданный уровень.
@param       AssetPath               Путь к ресурсу сохраняемого уровня.
             Например, /Game/MyFolder/MyAsset
@param   bIsPartitionedWorld Если true, то новая карта будет разбита на части.
@return      True, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |
| `` bIsPartitionedWorld `` | `` bool `` | — | `` false `` |

`` /Script/LevelEditor.LevelEditorSubsystem:NewLevel ``

## `` LevelEditorSubsystem:NewLevelFromTemplate ``

Закрыть текущий постоянный уровень (без сохранения). Создать новый уровень на основе другого уровня и сохранить его. Загрузить новый созданный уровень.
@param       AssetPath                               Путь ресурса сохраняемого уровня.
             т. е. /Game/MyFolder/MyAsset
@param       TemplateAssetPath               Уровень, используемый в качестве шаблона.
             т. е. /Game/MyFolder/MyAsset
@return      True, если операция завершится успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetPath `` | `` FString `` | — | — |
| `` TemplateAssetPath `` | `` FString `` | — | — |

`` /Script/LevelEditor.LevelEditorSubsystem:NewLevelFromTemplate ``

## `` LevelEditorSubsystem:PilotLevelActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorToPilot `` | `` AActor* `` | — | — |
| `` ViewportConfigKey `` | `` FName `` | — | `` None `` |

`` /Script/LevelEditor.LevelEditorSubsystem:PilotLevelActor ``

## `` LevelEditorSubsystem:SaveAllDirtyLevels ``

Сохраняет все уровни, загруженные в данный момент редактором мира.
@return      True, если операция завершается успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/LevelEditor.LevelEditorSubsystem:SaveAllDirtyLevels ``

## `` LevelEditorSubsystem:SaveCurrentLevel ``

Сохраняет указанный уровень. Чтобы иметь допустимый путь, уровень должен быть сохранён до этого хотя бы один раз.
@return      Возвращает true, если операция завершается успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/LevelEditor.LevelEditorSubsystem:SaveCurrentLevel ``

## `` LevelEditorSubsystem:SetAllowsCinematicControl ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bAllow `` | `` bool `` | — | — |
| `` ViewportConfigKey `` | `` FName `` | — | `` None `` |

`` /Script/LevelEditor.LevelEditorSubsystem:SetAllowsCinematicControl ``

## `` LevelEditorSubsystem:SetCurrentLevelByName ``

Установить текущий уровень, используемый редактором мира.
Если несколько уровней имеют одинаковое название, будет использоваться первое встретившееся название этого уровня.
@param       LevelName       Наименование уровня, к которому принадлежит актор (то же, что и в ContentBrowser).
@return      True, если операция завершается успешно.

Результат — `` bool ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelName `` | `` FName `` | — | — |

`` /Script/LevelEditor.LevelEditorSubsystem:SetCurrentLevelByName ``

## `` LevelEditorSubsystem:SetExactCameraView ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bExactCameraView `` | `` bool `` | — | — |
| `` ViewportConfigKey `` | `` FName `` | — | `` None `` |

`` /Script/LevelEditor.LevelEditorSubsystem:SetExactCameraView ``

## `` LevelEditorSubsystem:SetLevelViewportCameraInfo ``

Задаёт информацию о положении камеры для заданного окна просмотра редактора уровня.

@param        CameraLocation  Местоположение, в которое будет перемещена камера
@param        CameraRotation  Вращение, которое будет задано для камеры
@param        ViewportConfigKey       Целевое окно просмотра

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CameraLocation `` | `` FVector `` | — | — |
| `` CameraRotation `` | `` FRotator `` | — | — |
| `` ViewportConfigKey `` | `` FName `` | — | — |

`` /Script/LevelEditor.LevelEditorSubsystem:SetLevelViewportCameraInfo ``

## `` LevelEditorSubsystem:SetLevelViewportFOV ``

Задаёт горизонтальное поле зрения для заданного окна просмотра редактора уровня.

@param        FOV                                     Поле зрения, которое нужно установить для камеры. Значение будет ограничено диапазоном от 5 до 170 градусов
@param        ViewportConfigKey       Целевое окно просмотра

Результат — `` void ``.

Категория — Editor Scripting | Level Utility.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FOV `` | `` float `` | — | — |
| `` ViewportConfigKey `` | `` FName `` | — | — |

`` /Script/LevelEditor.LevelEditorSubsystem:SetLevelViewportFOV ``

## `` OnLevelEditorEditorCameraMoved__DelegateSignature ``

Delegate type for editor camera movement

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Location `` | `` FVector `` | out, reference, const | — |
| `` Rotation `` | `` FRotator `` | out, reference, const | — |
| `` ViewportType `` | `` TEnumAsByte<ELevelViewportType> `` | — | — |
| `` ViewIndex `` | `` int32 `` | — | — |

`` /Script/LevelEditor.OnLevelEditorEditorCameraMoved__DelegateSignature ``

## `` OnLevelEditorMapChanged__DelegateSignature ``

Delegate type for map change events ( Params: uint32 MapChangeFlags (MapChangeEventFlags) )

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MapChangeEventFlags `` | `` int32 `` | — | — |

`` /Script/LevelEditor.OnLevelEditorMapChanged__DelegateSignature ``

## `` OnLevelEditorMapOpened__DelegateSignature ``

Delegate type for triggering when a map is opened

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Filename `` | `` FString `` | — | — |
| `` bAsTemplate `` | `` bool `` | — | — |

`` /Script/LevelEditor.OnLevelEditorMapOpened__DelegateSignature ``

## `` OnLevelEditorPostSaveWorld__DelegateSignature ``

Delegate type for post save world events ( uint32 SaveFlags, UWorld* World, bool bSuccess )

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SaveFlags `` | `` int32 `` | — | — |
| `` World `` | `` UWorld* `` | — | — |
| `` bSuccess `` | `` bool `` | — | — |

`` /Script/LevelEditor.OnLevelEditorPostSaveWorld__DelegateSignature ``

## `` OnLevelEditorPreSaveWorld__DelegateSignature ``

Delegate type for pre save world events ( uint32 SaveFlags, UWorld* World )

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SaveFlags `` | `` int32 `` | — | — |
| `` World `` | `` UWorld* `` | — | — |

`` /Script/LevelEditor.OnLevelEditorPreSaveWorld__DelegateSignature ``

