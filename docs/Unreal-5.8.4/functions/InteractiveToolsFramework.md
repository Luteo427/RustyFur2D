# InteractiveToolsFramework

[Все модули](README.md)

## `` GizmoAxisSource:GetDirection ``

@return Возвращает вектор направления оси

Результат — `` FVector ``.

Флаги — Native, Public, HasDefaults, Const.

`` /Script/InteractiveToolsFramework.GizmoAxisSource:GetDirection ``

## `` GizmoAxisSource:GetOrigin ``

@return Точка начала координат оси

Результат — `` FVector ``.

Флаги — Native, Public, HasDefaults, Const.

`` /Script/InteractiveToolsFramework.GizmoAxisSource:GetOrigin ``

## `` GizmoAxisSource:GetTangentVectors ``

Получить два касательных вектора, ортогональных вектору направления.
@warning Действительно, только если HasTangentVectors() возвращает "true"

Результат — `` void ``.

Флаги — Native, Public, HasOutParms, HasDefaults, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TangentXOut `` | `` FVector `` | out | — |
| `` TangentYOut `` | `` FVector `` | out | — |

`` /Script/InteractiveToolsFramework.GizmoAxisSource:GetTangentVectors ``

## `` GizmoAxisSource:HasTangentVectors ``

@return Возвращает "true", если у этого AxisSource имеются векторы касательных, перпендикулярные вектору направления

Результат — `` bool ``.

Флаги — Native, Public, Const.

`` /Script/InteractiveToolsFramework.GizmoAxisSource:HasTangentVectors ``

## `` GizmoBaseComponent:UpdateHoverState ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bHoveringIn `` | `` bool `` | — | — |

`` /Script/InteractiveToolsFramework.GizmoBaseComponent:UpdateHoverState ``

## `` GizmoBaseComponent:UpdateWorldLocalState ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bWorldIn `` | `` bool `` | — | — |

`` /Script/InteractiveToolsFramework.GizmoBaseComponent:UpdateWorldLocalState ``

## `` GizmoClickMultiTarget:UpdateHittableState ``

Обновляет состояние возможности попадания указанной части графического ориентира.

Результат — `` void ``.

Флаги — Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bHittable `` | `` bool `` | — | — |
| `` InPartIdentifier `` | `` uint32 `` | — | — |

`` /Script/InteractiveToolsFramework.GizmoClickMultiTarget:UpdateHittableState ``

## `` GizmoClickMultiTarget:UpdateHoverState ``

Обновляет состояние наведения курсора на указанную часть графического ориентира, указывая, находится ли в данный момент устройство ввода в состоянии наведения курсора
на стандартный графический ориентир.

Результат — `` void ``.

Флаги — Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bHovering `` | `` bool `` | — | — |
| `` InPartIdentifier `` | `` uint32 `` | — | — |

`` /Script/InteractiveToolsFramework.GizmoClickMultiTarget:UpdateHoverState ``

## `` GizmoClickMultiTarget:UpdateInteractingState ``

Обновляет состояние взаимодействия указанной части графического ориентира, указывая, происходит ли взаимодействие со
стандартным графическим ориентиром, обычно в ситуациях нажатия и перетаскивания стандартного графического ориентира устройством ввода.

Результат — `` void ``.

Флаги — Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInteracting `` | `` bool `` | — | — |
| `` InPartIdentifier `` | `` uint32 `` | — | — |

`` /Script/InteractiveToolsFramework.GizmoClickMultiTarget:UpdateInteractingState ``

## `` GizmoClickMultiTarget:UpdateSelectedState ``

Обновляет выбранное состояние указанной части графического ориентира, сообщая, если на данный момент эта часть выбрана,
обычно при нажатии устройством ввода на стандартный графический ориентир.

Результат — `` void ``.

Флаги — Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSelected `` | `` bool `` | — | — |
| `` InPartIdentifier `` | `` uint32 `` | — | — |

`` /Script/InteractiveToolsFramework.GizmoClickMultiTarget:UpdateSelectedState ``

## `` GizmoClickMultiTarget:UpdateSubdueState ``

Обновляет состояние затенения указанной части графического ориентира, сообщая, когда внешний вид элемента должен быть затенён/когда элемент должен иметь фон,
обычно после взаимодействия с одним графическим ориентиром из набора, состоящим из трёх осей, — два графических ориентира, с которыми не происходит взаимодействие, будут затенены.

Результат — `` void ``.

Флаги — Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSubdued `` | `` bool `` | — | — |
| `` InPartIdentifier `` | `` uint32 `` | — | — |

`` /Script/InteractiveToolsFramework.GizmoClickMultiTarget:UpdateSubdueState ``

## `` GizmoClickTarget:UpdateHoverState ``

Обновляет состояние наведения курсора, указывая, находится ли в данный момент устройство ввода в состоянии наведения курсора на стандартный графический ориентир.
Для этого параметра должно быть установлено значение false при начале взаимодействия с графическим ориентиром.

Результат — `` void ``.

Флаги — Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bHovering `` | `` bool `` | — | — |

`` /Script/InteractiveToolsFramework.GizmoClickTarget:UpdateHoverState ``

## `` GizmoClickTarget:UpdateInteractingState ``

Обновляет состояние взаимодействия, указывая, происходит ли взаимодействие со стандартным графическим ориентиром,
обычно в ситуациях нажатия и перетаскивания стандартного графического ориентира устройством ввода.

Результат — `` void ``.

Флаги — Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInteracting `` | `` bool `` | — | — |

`` /Script/InteractiveToolsFramework.GizmoClickTarget:UpdateInteractingState ``

## `` GizmoClickTarget:UpdateSelectedState ``

Обновляет выбранное состояние, сообщая, если на данный момент графический ориентир выбран,
обычно при нажатии устройством ввода на стандартный графический ориентир.

Результат — `` void ``.

Флаги — Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSelected `` | `` bool `` | — | — |

`` /Script/InteractiveToolsFramework.GizmoClickTarget:UpdateSelectedState ``

## `` GizmoClickTarget:UpdateSubdueState ``

Обновляет состояние затенения, сообщая, когда внешний вид элемента должен быть затенён/когда элемент должен иметь фон,
обычно после взаимодействия с одним графическим ориентиром из набора, состоящим из трёх осей, — два графических ориентира, с которыми не происходит взаимодействие, будут затенены.

Результат — `` void ``.

Флаги — Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSubdued `` | `` bool `` | — | — |

`` /Script/InteractiveToolsFramework.GizmoClickTarget:UpdateSubdueState ``

## `` GizmoFloatParameterSource:BeginModify ``

уведомить ParameterSource о скором начале изменения параметра

Результат — `` void ``.

Флаги — Native, Public.

`` /Script/InteractiveToolsFramework.GizmoFloatParameterSource:BeginModify ``

## `` GizmoFloatParameterSource:EndModify ``

уведомить ParameterSource о завершении изменения параметра

Результат — `` void ``.

Флаги — Native, Public.

`` /Script/InteractiveToolsFramework.GizmoFloatParameterSource:EndModify ``

## `` GizmoFloatParameterSource:GetParameter ``

@return Возвращает значение параметра

Результат — `` float ``.

Флаги — Native, Public, Const.

`` /Script/InteractiveToolsFramework.GizmoFloatParameterSource:GetParameter ``

## `` GizmoFloatParameterSource:SetParameter ``

задать значение параметра

Результат — `` void ``.

Флаги — Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewValue `` | `` float `` | — | — |

`` /Script/InteractiveToolsFramework.GizmoFloatParameterSource:SetParameter ``

## `` GizmoRenderMultiTarget:UpdateVisibilityState ``

Обновляет состояние видимости указанной части графического ориентира.

Результат — `` void ``.

Флаги — Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bVisible `` | `` bool `` | — | — |
| `` InPartIdentifier `` | `` uint32 `` | — | — |

`` /Script/InteractiveToolsFramework.GizmoRenderMultiTarget:UpdateVisibilityState ``

## `` GizmoStateTarget:BeginUpdate ``

Прежде чем стандартным графическим ориентиром начинается изменение параметра (через ParameterSource), вызывается BeginUpdate

Результат — `` void ``.

Флаги — Native, Public.

`` /Script/InteractiveToolsFramework.GizmoStateTarget:BeginUpdate ``

## `` GizmoStateTarget:CancelUpdate ``

CancelUpdate вызывается, когда графический ориентир завершает и отменяет изменение параметра (через ParameterSource)

Результат — `` void ``.

Флаги — Native, Public.

`` /Script/InteractiveToolsFramework.GizmoStateTarget:CancelUpdate ``

## `` GizmoStateTarget:EndUpdate ``

EndUpdate вызывается, когда стандартный графический ориентир завершает изменение параметра (через ParameterSource)

Результат — `` void ``.

Флаги — Native, Public.

`` /Script/InteractiveToolsFramework.GizmoStateTarget:EndUpdate ``

## `` GizmoTransformSource:GetTransform ``

В метаданных движка назначение этой функции не описано.

Результат — `` FTransform ``.

Флаги — Native, Public, HasDefaults, Const.

`` /Script/InteractiveToolsFramework.GizmoTransformSource:GetTransform ``

## `` GizmoTransformSource:SetTransform ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Native, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewTransform `` | `` FTransform `` | out, reference, const | — |

`` /Script/InteractiveToolsFramework.GizmoTransformSource:SetTransform ``

## `` GizmoVec2ParameterSource:BeginModify ``

уведомить ParameterSource о скором начале изменения параметра

Результат — `` void ``.

Флаги — Native, Public.

`` /Script/InteractiveToolsFramework.GizmoVec2ParameterSource:BeginModify ``

## `` GizmoVec2ParameterSource:EndModify ``

уведомить ParameterSource о завершении изменения параметра

Результат — `` void ``.

Флаги — Native, Public.

`` /Script/InteractiveToolsFramework.GizmoVec2ParameterSource:EndModify ``

## `` GizmoVec2ParameterSource:GetParameter ``

@return Возвращает значение параметра

Результат — `` FVector2D ``.

Флаги — Native, Public, HasDefaults, Const.

`` /Script/InteractiveToolsFramework.GizmoVec2ParameterSource:GetParameter ``

## `` GizmoVec2ParameterSource:SetParameter ``

задать значение параметра

Результат — `` void ``.

Флаги — Native, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewValue `` | `` FVector2D `` | out, reference, const | — |

`` /Script/InteractiveToolsFramework.GizmoVec2ParameterSource:SetParameter ``

