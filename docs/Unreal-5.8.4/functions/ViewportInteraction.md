# ViewportInteraction

[Все модули](README.md)

## `` ViewportInteractor:CanCarry ``

Получает данные о том, может ли интерактор переносить объект

Результат — `` bool ``.

Категория — Interactor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ViewportInteraction.ViewportInteractor:CanCarry ``

## `` ViewportInteractor:GetDraggingMode ``

Получает текущий режим перетаскивания данных для этого интерактора

Результат — `` EViewportInteractionDraggingMode ``.

Категория — Interactor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ViewportInteraction.ViewportInteractor:GetDraggingMode ``

## `` ViewportInteractor:GetHitResultGizmoFilterMode ``

Получает текущий режим фильтрации графического ориентира, используемый для взаимодействия

Результат — `` EHitResultGizmoFilterMode ``.

Категория — Interactor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ViewportInteraction.ViewportInteractor:GetHitResultGizmoFilterMode ``

## `` ViewportInteractor:GetHoverLocation ``

Получает местоположение лазерного курсора интерактора

Результат — `` FVector ``.

Категория — Interactor.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

`` /Script/ViewportInteraction.ViewportInteractor:GetHoverLocation ``

## `` ViewportInteractor:GetLaserPointer ``

Получает начальную и конечную точку лазерного указателя для указанной руки

@param LasertPointerStart    (Вывод) Начальное местоположение лазерного указателя в мировом пространстве
@param LasertPointerEnd              (Вывод) Конечное местоположение лазерного указателя в мировом пространстве
@param bEvenIfBlocked                Если true, возвращает лазерный указатель, даже если перед рукой находится интерфейс (по умолчанию — false)
@param LaserLengthOverride   При значении ноль используется длина лазера по умолчанию (VREdMode::GetLaserLength)

@return      True, если есть данные контроллера движения для этой руки и можно вернуть действительный результат

Результат — `` bool ``.

Категория — Interactor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LaserPointerStart `` | `` FVector `` | out | — |
| `` LaserPointerEnd `` | `` FVector `` | out | — |
| `` bEvenIfBlocked `` | `` bool `` | const | `` false `` |
| `` LaserLengthOverride `` | `` float `` | const | `` 0.000000 `` |

`` /Script/ViewportInteraction.ViewportInteractor:GetLaserPointer ``

## `` ViewportInteractor:GetLastRoomSpaceTransform ``

Получает последнее преобразование руки интерактора в локальном пространстве отслеживания

Результат — `` FTransform ``.

Категория — Interactor.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/ViewportInteraction.ViewportInteractor:GetLastRoomSpaceTransform ``

## `` ViewportInteractor:GetLastTransform ``

Получает последнее преобразование мира для этого интерактора

Результат — `` FTransform ``.

Категория — Interactor.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/ViewportInteraction.ViewportInteractor:GetLastTransform ``

## `` ViewportInteractor:GetOtherInteractor ``

Получает парный интерактор, назначенный взаимодействием мира, может возвращать пустое значение (null) при отсутствии другого интерактора

Результат — `` UViewportInteractor* ``.

Категория — Interactor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ViewportInteraction.ViewportInteractor:GetOtherInteractor ``

## `` ViewportInteractor:GetRoomSpaceTransform ``

Получает преобразование руки интерактора в локальном пространстве отслеживания

Результат — `` FTransform ``.

Категория — Interactor.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/ViewportInteraction.ViewportInteractor:GetRoomSpaceTransform ``

## `` ViewportInteractor:GetTransform ``

Получает преобразование мира для этого интерактора

Результат — `` FTransform ``.

Категория — Interactor.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/ViewportInteraction.ViewportInteractor:GetTransform ``

## `` ViewportInteractor:GetTransformAndForwardVector ``

Создаёт преобразование руки и вектор движения вперёд для лазерного указателя для данной руки

@param OutHandTransform      Преобразование созданной руки
@param OutForwardVector      Вектор движения вперёд руки

@return      True, если есть данные контроллера движения для этой руки и можно вернуть действительный результат

Результат — `` bool ``.

Категория — Interactor.

Флаги — RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutHandTransform `` | `` FTransform `` | out | — |
| `` OutForwardVector `` | `` FVector `` | out | — |

`` /Script/ViewportInteraction.ViewportInteractor:GetTransformAndForwardVector ``

## `` ViewportInteractor:GetWorldInteraction ``

Получает взаимодействие с миром

Результат — `` UViewportWorldInteraction* ``.

Категория — Interactor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ViewportInteraction.ViewportInteractor:GetWorldInteraction ``

## `` ViewportInteractor:HandleInputAxis_BP ``

Подлежит переопределению. Вызывается HandleInputAxis до делегатов и реализации ввода по умолчанию

Результат — `` void ``.

Категория — Interactor.

Флаги — RequiredAPI, Event, Protected, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Action `` | `` FViewportActionKeyInput `` | out, reference, const | — |
| `` Key `` | `` FKey `` | const | — |
| `` Delta `` | `` float `` | const | — |
| `` DeltaTime `` | `` float `` | const | — |
| `` bOutWasHandled `` | `` bool `` | out | — |

`` /Script/ViewportInteraction.ViewportInteractor:HandleInputAxis_BP ``

## `` ViewportInteractor:HandleInputKey_BP ``

Подлежит переопределению. Вызывается HandleInputKey до делегатов и реализации ввода по умолчанию

Результат — `` void ``.

Категория — Interactor.

Флаги — RequiredAPI, Event, Protected, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Action `` | `` FViewportActionKeyInput `` | out, reference, const | — |
| `` Key `` | `` FKey `` | const | — |
| `` Event `` | `` TEnumAsByte<EInputEvent> `` | const | — |
| `` bOutWasHandled `` | `` bool `` | out | — |

`` /Script/ViewportInteraction.ViewportInteractor:HandleInputKey_BP ``

## `` ViewportInteractor:IsHoveringOverGizmo ``

Наведён ли лазер интерактора на манипулятор графического ориентира

Результат — `` bool ``.

Категория — Interactor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ViewportInteraction.ViewportInteractor:IsHoveringOverGizmo ``

## `` ViewportInteractor:SetCanCarry ``

Задаёт возможность переноса объекта интерактором

Результат — `` void ``.

Категория — Interactor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInCanCarry `` | `` bool `` | const | — |

`` /Script/ViewportInteraction.ViewportInteractor:SetCanCarry ``

## `` ViewportInteractor:SetDraggingMode ``

Задаёт текущий режим перетаскивания для этого интерактора

Результат — `` void ``.

Категория — Interactor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewDraggingMode `` | `` EViewportInteractionDraggingMode `` | const | — |

`` /Script/ViewportInteraction.ViewportInteractor:SetDraggingMode ``

## `` ViewportInteractor:SetHitResultGizmoFilterMode ``

Задаёт текущий режим фильтрации графического ориентира, используемый для взаимодействия

Результат — `` void ``.

Категория — Interactor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` newFilter `` | `` EHitResultGizmoFilterMode `` | — | — |

`` /Script/ViewportInteraction.ViewportInteractor:SetHitResultGizmoFilterMode ``

## `` ViewportInteractor:Shutdown ``

Когда ViewportWorldInteraction прекращает работу, взаимодействующие элементы также останавливаются

Результат — `` void ``.

Категория — Interactor.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

`` /Script/ViewportInteraction.ViewportInteractor:Shutdown ``

## `` ViewportInteractor:Tick ``

Обновить для этого интерактора, вызываемого ViewportWorldInteraction

Результат — `` void ``.

Категория — Interactor.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DeltaTime `` | `` float `` | const | — |

`` /Script/ViewportInteraction.ViewportInteractor:Tick ``

## `` ViewportTransformer:CanAlignToActors ``

@return Возможно ли использовать этот преобразователь для выравнивания его трансформируемого объекта по акторам в сцене

Результат — `` bool ``.

Флаги — Native, Public, Const.

`` /Script/ViewportInteraction.ViewportTransformer:CanAlignToActors ``

## `` ViewportTransformer:Init ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InitViewportWorldInteraction `` | `` UViewportWorldInteraction* `` | — | — |

`` /Script/ViewportInteraction.ViewportTransformer:Init ``

## `` ViewportTransformer:OnStartDragging ``

Момент начала перетаскивания

Результат — `` void ``.

Флаги — Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Interactor `` | `` UViewportInteractor* `` | — | — |

`` /Script/ViewportInteraction.ViewportTransformer:OnStartDragging ``

## `` ViewportTransformer:OnStopDragging ``

Момент окончания перетаскивания

Результат — `` void ``.

Флаги — Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Interactor `` | `` UViewportInteractor* `` | — | — |

`` /Script/ViewportInteraction.ViewportTransformer:OnStopDragging ``

## `` ViewportTransformer:ShouldCenterTransformGizmoPivot ``

@return True, если нужно выровнять графический ориентир по центру границ всех выбранных объектов, когда выбрано более одного. В противном случае он будет в опорной точке последнего трансформируемого объекта, по аналогии с выбором актора в старом редакторе

Результат — `` bool ``.

Флаги — Native, Public, Const.

`` /Script/ViewportInteraction.ViewportTransformer:ShouldCenterTransformGizmoPivot ``

## `` ViewportTransformer:Shutdown ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Native, Public.

`` /Script/ViewportInteraction.ViewportTransformer:Shutdown ``

## `` ViewportWorldInteraction:AddActorToExcludeFromHitTests ``

Добавляет актора к списку акторов, чтобы ни при каких обстоятельствах не разрешать интерактору выполнять попадание в сцене.  Не выбрано.  Без парения.
Нет необходимости удалять акторов из этого списка.  Они исчезнут из него автоматически после уничтожения.

@param       ActorToExcludeFromHitTests      Актор, который следует навсегда исключить из проверок попадания

Результат — `` void ``.

Категория — ViewportWorldInteraction.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorToExcludeFromHitTests `` | `` AActor* `` | — | — |

`` /Script/ViewportInteraction.ViewportWorldInteraction:AddActorToExcludeFromHitTests ``

## `` ViewportWorldInteraction:AddInteractor ``

Добавляет интерактор к взаимодействию с миром

Результат — `` void ``.

Категория — ViewportWorldInteraction.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Interactor `` | `` UViewportInteractor* `` | — | — |

`` /Script/ViewportInteraction.ViewportWorldInteraction:AddInteractor ``

## `` ViewportWorldInteraction:GetHeadTransform ``

Получает преобразование окна просмотра / VR-шлема пользователя в мировом пространстве

Результат — `` FTransform ``.

Категория — ViewportWorldInteraction.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/ViewportInteraction.ViewportWorldInteraction:GetHeadTransform ``

## `` ViewportWorldInteraction:GetInteractors ``

Получает все интеракторы

Результат — `` TArray<UViewportInteractor*> ``.

Категория — ViewportWorldInteraction.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ViewportInteraction.ViewportWorldInteraction:GetInteractors ``

## `` ViewportWorldInteraction:GetRoomSpaceHeadTransform ``

Получает преобразование окна просмотра / VR-шлема пользователя в пространстве помещения

Результат — `` FTransform ``.

Категория — ViewportWorldInteraction.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/ViewportInteraction.ViewportWorldInteraction:GetRoomSpaceHeadTransform ``

## `` ViewportWorldInteraction:GetRoomTransform ``

Получает преобразование пространства мира калиброванного начала координат VR-комнаты.  При использовании сидячего VR-устройства это будет похоже
 на преобразование мира камеры (до того, как будут применены какие-либо настройки положения или вращения VR-шлема).

Результат — `` FTransform ``.

Категория — ViewportWorldInteraction.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/ViewportInteraction.ViewportWorldInteraction:GetRoomTransform ``

## `` ViewportWorldInteraction:GetTransformGizmoActor ``

Получает актор графического ориентира преобразования или возвращает пустое значение (null), если в данный момент его не существует

Результат — `` ABaseTransformGizmo* ``.

Категория — ViewportWorldInteraction.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ViewportInteraction.ViewportWorldInteraction:GetTransformGizmoActor ``

## `` ViewportWorldInteraction:GetWorldScaleFactor ``

Получает коэффициент масштабирования мира, который можно умножить на вектор масштаба для преобразования в пространство помещения

Результат — `` float ``.

Категория — ViewportWorldInteraction.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ViewportInteraction.ViewportWorldInteraction:GetWorldScaleFactor ``

## `` ViewportWorldInteraction:RemoveInteractor ``

Удаляет интерактор из взаимодействия с миром и удаляет его из парного интерактора, если таковой имеется

Результат — `` void ``.

Категория — ViewportWorldInteraction.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Interactor `` | `` UViewportInteractor* `` | — | — |

`` /Script/ViewportInteraction.ViewportWorldInteraction:RemoveInteractor ``

## `` ViewportWorldInteraction:SetHeadTransform ``

Устанавливает новое преобразование для комнаты, чтобы VR-шлем выравнивался по новому преобразованию.
              Голова держится на уровне земли и поворачивается только по рысканию

Результат — `` void ``.

Категория — ViewportWorldInteraction.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewHeadTransform `` | `` FTransform `` | out, reference, const | — |

`` /Script/ViewportInteraction.ViewportWorldInteraction:SetHeadTransform ``

## `` ViewportWorldInteraction:SetRoomTransformForNextFrame ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ViewportWorldInteraction.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewRoomTransform `` | `` FTransform `` | out, reference, const | — |

`` /Script/ViewportInteraction.ViewportWorldInteraction:SetRoomTransformForNextFrame ``

## `` ViewportWorldInteraction:SetWorldToMetersScale ``

Задаёт значение GNewWorldToMetersScale

Результат — `` void ``.

Категория — ViewportWorldInteraction.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewWorldToMetersScale `` | `` float `` | const | — |
| `` bCompensateRoomWorldScale `` | `` bool `` | const | `` false `` |

`` /Script/ViewportInteraction.ViewportWorldInteraction:SetWorldToMetersScale ``

