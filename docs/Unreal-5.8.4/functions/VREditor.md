# VREditor

[Все модули](README.md)

## `` VREditorInteractor:GetControllerHandSide ``

Задаёт EControllerHand для этого motioncontroller

Результат — `` FName ``.

Категория — UVREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorInteractor:GetControllerHandSide ``

## `` VREditorInteractor:GetControllerSide ``

Получить сторону контроллера

Результат — `` EControllerHand ``.

Категория — UVREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorInteractor:GetControllerSide ``

## `` VREditorInteractor:GetControllerType ``

Возвращает тип этого контроллера для асимметричных схем управления

Результат — `` EControllerType ``.

Категория — VREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorInteractor:GetControllerType ``

## `` VREditorInteractor:GetHMDDeviceType ``

@return Возвращает тип используемого VR-шлема

Результат — `` FName ``.

Категория — UVREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorInteractor:GetHMDDeviceType ``

## `` VREditorInteractor:GetLaserEnd ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — UVREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorInteractor:GetLaserEnd ``

## `` VREditorInteractor:GetLaserStart ``

Блоки получения и блоки установки

Результат — `` FVector ``.

Категория — UVREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorInteractor:GetLaserStart ``

## `` VREditorInteractor:GetLastTrackpadPosition ``

Получить последнее положение сенсорной панели или аналогового джойстика

Результат — `` FVector2D ``.

Категория — UVREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorInteractor:GetLastTrackpadPosition ``

## `` VREditorInteractor:GetMotionControllerComponent ``

Получить компонент motioncontroller этого элемента

Результат — `` UMotionControllerComponent* ``.

Категория — UVREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorInteractor:GetMotionControllerComponent ``

## `` VREditorInteractor:GetSelectAndMoveTriggerValue ``

Получить значение триггера

Результат — `` float ``.

Категория — VREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorInteractor:GetSelectAndMoveTriggerValue ``

## `` VREditorInteractor:GetSlideDelta ``

Возвращает дельту смещения при толкании и тяге объектов. Требуется реализация в производных классах (например, сенсорная панель для контроллера Vive или колёсико прокрутки для мыши)

Результат — `` float ``.

Категория — UVREditorInteractor.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent, Const.

`` /Script/VREditor.VREditorInteractor:GetSlideDelta ``

## `` VREditorInteractor:GetTeleportActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` AVREditorTeleporter* ``.

Категория — UVREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/VREditor.VREditorInteractor:GetTeleportActor ``

## `` VREditorInteractor:GetTrackpadPosition ``

Получить текущее положение сенсорной панели или аналогового джойстика

Результат — `` FVector2D ``.

Категория — UVREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorInteractor:GetTrackpadPosition ``

## `` VREditorInteractor:Init ``

Инициализировать значения по умолчанию

Результат — `` void ``.

Категория — UVREditorInteractor.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVRMode `` | `` UVREditorMode* `` | — | — |

`` /Script/VREditor.VREditorInteractor:Init ``

## `` VREditorInteractor:IsClickingOnUI ``

Получает, если элемент нажимает на любой пользовательский интерфейс

Результат — `` bool ``.

Категория — VREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorInteractor:IsClickingOnUI ``

## `` VREditorInteractor:IsHoveringOverUI ``

Получает, если интерактор наводится на интерфейс

Результат — `` bool ``.

Категория — VREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorInteractor:IsHoveringOverUI ``

## `` VREditorInteractor:IsTouchingTrackpad ``

Проверить, осуществляется ли касание сенсорной панели в настоящее время

Результат — `` bool ``.

Категория — UVREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorInteractor:IsTouchingTrackpad ``

## `` VREditorInteractor:ReplaceHandMeshComponent ``

Заменить сетку контроллера VR по умолчанию на пользовательскую.

Результат — `` void ``.

Категория — VREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewMesh `` | `` UStaticMesh* `` | — | — |
| `` MeshScale `` | `` FVector `` | — | `` 1.000000,1.000000,1.000000 `` |

`` /Script/VREditor.VREditorInteractor:ReplaceHandMeshComponent ``

## `` VREditorInteractor:SetControllerHandSide ``

Задаёт EControllerHand для этого motioncontroller

Результат — `` void ``.

Категория — UVREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControllerHandSide `` | `` FName `` | const | — |

`` /Script/VREditor.VREditorInteractor:SetControllerHandSide ``

## `` VREditorInteractor:SetControllerType ``

Задать тип этого контроллера для асимметричных схем управления

Результат — `` void ``.

Категория — VREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControllerType `` | `` EControllerType `` | const | — |

`` /Script/VREditor.VREditorInteractor:SetControllerType ``

## `` VREditorInteractor:SetForceLaserColor ``

В следующем кадре это будет использовано в качестве цвета для лазера

Результат — `` void ``.

Категория — UVREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InColor `` | `` FLinearColor `` | out, reference, const | — |

`` /Script/VREditor.VREditorInteractor:SetForceLaserColor ``

## `` VREditorInteractor:SetForceShowLaser ``

Задать, нужно ли показывать лазер

Результат — `` void ``.

Категория — UVREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInForceShow `` | `` bool `` | const | — |

`` /Script/VREditor.VREditorInteractor:SetForceShowLaser ``

## `` VREditorInteractor:SetupComponent ``

Настраивает все компоненты

Результат — `` void ``.

Категория — UVREditorInteractor.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwningActor `` | `` AActor* `` | — | — |

`` /Script/VREditor.VREditorInteractor:SetupComponent ``

## `` VREditorInteractor:TryOverrideControllerType ``

Временно задать тип этого контроллера для асимметричных схем управления.
Нельзя переопределить тип контроллера, если переопределение уже существует.
Удалить временный тип контроллера с помощью EControllerType::Unknown
@return Возвращает true, если тип контроллера изменён

Результат — `` bool ``.

Категория — VREditorInteractor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControllerType `` | `` EControllerType `` | const | — |

`` /Script/VREditor.VREditorInteractor:TryOverrideControllerType ``

## `` VREditorInteractor:UpdateHandMeshRelativeTransform ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Native, Event, Protected, BlueprintEvent.

`` /Script/VREditor.VREditorInteractor:UpdateHandMeshRelativeTransform ``

## `` VREditorMode:GetWorldScaleFactor ``

Получает коэффициент масштабирования мира, который можно умножить на вектор масштаба для преобразования в пространство помещения

Результат — `` float ``.

Категория — VREditorMode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorMode:GetWorldScaleFactor ``

## `` VREditorMode:IsInGameView ``

Возвращает значение, указывающее, активно ли в данный момент игровое представление.

Результат — `` bool ``.

Категория — VREditorMode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorMode:IsInGameView ``

## `` VREditorMode:SetGameView ``

Показать сцену максимально приближённо к тому, как она будет выглядеть в среде выполнения (в отличие от среды редактирования).

Результат — `` void ``.

Категория — VREditorMode.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bGameView `` | `` bool `` | — | — |

`` /Script/VREditor.VREditorMode:SetGameView ``

## `` VREditorTeleporter:DoTeleport ``

Выполнить и завершить телепортацию.

Результат — `` void ``.

Категория — Teleporter.

Флаги — Final, RequiredAPI, Native, Private, BlueprintCallable.

`` /Script/VREditor.VREditorTeleporter:DoTeleport ``

## `` VREditorTeleporter:GetInteractorTryingTeleport ``

Получить актор, с которым мы в данный момент пытаемся телепортироваться.
Действительно во время прицеливания и телепортации.

Результат — `` UViewportInteractor* ``.

Категория — Teleporter.

Флаги — Final, RequiredAPI, Native, Private, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorTeleporter:GetInteractorTryingTeleport ``

## `` VREditorTeleporter:GetSlideDelta ``

Получить дельту скольжения для нажима/отжима или масштабирования телепорта

Результат — `` float ``.

Категория — Teleporter.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Interactor `` | `` UVREditorInteractor* `` | — | — |
| `` Axis `` | `` bool `` | const | — |

`` /Script/VREditor.VREditorTeleporter:GetSlideDelta ``

## `` VREditorTeleporter:GetVRMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` UVREditorMode* ``.

Категория — Teleporter.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorTeleporter:GetVRMode ``

## `` VREditorTeleporter:Init ``

Инициализирует телепорт

Результат — `` void ``.

Категория — Teleporter.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMode `` | `` UVREditorMode* `` | — | — |

`` /Script/VREditor.VREditorTeleporter:Init ``

## `` VREditorTeleporter:IsAiming ``

В данный момент происходит прицеливание на телепорт.

Результат — `` bool ``.

Категория — Teleporter.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorTeleporter:IsAiming ``

## `` VREditorTeleporter:IsTeleporting ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Teleporter.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VREditorTeleporter:IsTeleporting ``

## `` VREditorTeleporter:SetColor ``

Устанавливает цвет визуальных эффектов телепорта

Результат — `` void ``.

Категория — Teleporter.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Color `` | `` FLinearColor `` | out, reference, const | — |

`` /Script/VREditor.VREditorTeleporter:SetColor ``

## `` VREditorTeleporter:SetVisibility ``

Скрыть или показать визуальные элементы телепорта

Результат — `` void ``.

Категория — Teleporter.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bVisible `` | `` bool `` | const | — |

`` /Script/VREditor.VREditorTeleporter:SetVisibility ``

## `` VREditorTeleporter:Shutdown ``

Отключает телепорт

Результат — `` void ``.

Категория — Teleporter.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

`` /Script/VREditor.VREditorTeleporter:Shutdown ``

## `` VREditorTeleporter:StartAiming ``

Функции, вызываемые для обработки телепортации в режиме навигации

Результат — `` void ``.

Категория — Teleporter.

Флаги — Final, RequiredAPI, Native, Private, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Interactor `` | `` UViewportInteractor* `` | — | — |

`` /Script/VREditor.VREditorTeleporter:StartAiming ``

## `` VREditorTeleporter:StartTeleport ``

Начать телепортацию; выполняет трассировку луча с учётом перемещения руки и рассчитывает местоположения для линейной интерполяции движения при телепортации

Результат — `` void ``.

Категория — Teleporter.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

`` /Script/VREditor.VREditorTeleporter:StartTeleport ``

## `` VREditorTeleporter:StopAiming ``

Отменить режим прицеливания на телепорт без выполнения телепортации

Результат — `` void ``.

Категория — Teleporter.

Флаги — Final, RequiredAPI, Native, Private, BlueprintCallable.

`` /Script/VREditor.VREditorTeleporter:StopAiming ``

## `` VREditorTeleporter:TeleportDone ``

Вызывается после завершения телепортации для очистки

Результат — `` void ``.

Категория — Teleporter.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

`` /Script/VREditor.VREditorTeleporter:TeleportDone ``

## `` VRScoutingInteractor:GetGizmoMode ``

Получает режим графического ориентира для выбранного объекта

Результат — `` EGizmoHandleTypes ``.

Категория — Scouting.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VRScoutingInteractor:GetGizmoMode ``

## `` VRScoutingInteractor:GetInputComponent ``

Возвращает текущий InputComponent. Принимает значение NULL, если для bReceivesEditorInput не установлено значение true.

Результат — `` UInputComponent* ``.

Категория — Input|Editor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VRScoutingInteractor:GetInputComponent ``

## `` VRScoutingInteractor:GetReceivesEditorInput ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Input|Editor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VREditor.VRScoutingInteractor:GetReceivesEditorInput ``

## `` VRScoutingInteractor:GetSelectedActors ``

Получает все акторы, которые они выбраны в редакторе мира

Результат — `` TArray<AActor*> ``.

Категория — Scouting.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/VREditor.VRScoutingInteractor:GetSelectedActors ``

## `` VRScoutingInteractor:SetGizmoMode ``

Устанавливает режим графического ориентира для выбранного объекта

Результат — `` void ``.

Категория — Scouting.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGizmoMode `` | `` EGizmoHandleTypes `` | — | — |

`` /Script/VREditor.VRScoutingInteractor:SetGizmoMode ``

## `` VRScoutingInteractor:SetReceivesEditorInput ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Input|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInValue `` | `` bool `` | — | — |

`` /Script/VREditor.VRScoutingInteractor:SetReceivesEditorInput ``

