# PerformanceCaptureWorkflowRuntime

[Все модули](README.md)

## `` PCapPropComponent:CalculateDynamicOffset ``

Реализуемое в схеме Blueprint событие для активации расчёта смещения местоположения
перед его применением
к преобразованию управляемого компонента.@return Местонахождение в родительском пространстве, применяемое к преобразованию объекта окружения

`` /Script/PerformanceCaptureWorkflowRuntime.PCapPropComponent:CalculateDynamicOffset ``

## `` PCapPropComponent:GetAttachBones ``

Возвращает список костей из указанного списка DynamicAttachmentCharacters.
@return Список костей для использования в переменной DynamicConstraintAttachBones

`` /Script/PerformanceCaptureWorkflowRuntime.PCapPropComponent:GetAttachBones ``

## `` PCapPropComponent:GetControlledComponent ``

Возвращает компонент, управляемый данным компонентом. Может вернуть пустое значение (null).

`` /Script/PerformanceCaptureWorkflowRuntime.PCapPropComponent:GetControlledComponent ``

## `` PCapPropComponent:GetEvaluateLiveLinkData ``

Получить состояние расчёта LiveLink. Субъект должен иметь тип роли анимации.
@return — логическое выражение с результатом расчёта данных параметра "Относится к LiveLink".

`` /Script/PerformanceCaptureWorkflowRuntime.PCapPropComponent:GetEvaluateLiveLinkData ``

## `` PCapPropComponent:GetLiveLinkSubject ``

Получить название субъекта LiveLink.
@return Текущий субъект LiveLink FLiveLinkSubjectName.

`` /Script/PerformanceCaptureWorkflowRuntime.PCapPropComponent:GetLiveLinkSubject ``

## `` PCapPropComponent:SetControlledComponent ``

Задаёт компонент, управляемый данным компонентом. Компонент должен находиться в пределах того же актора, что и компонент этого объекта окружения.

`` /Script/PerformanceCaptureWorkflowRuntime.PCapPropComponent:SetControlledComponent ``

## `` PCapPropComponent:SetEvaluateLiveLinkData ``

Задать данные LiveLink для обновления позы скелетной сетки.
@param bEvaluateLinkLink Двигать или останавливать контролируемую сетку с учётом данных субъекта LiveLink.

`` /Script/PerformanceCaptureWorkflowRuntime.PCapPropComponent:SetEvaluateLiveLinkData ``

## `` PCapPropComponent:SetGlobalScale ``

Обновление коэффициента масштабирования, применяемого к входящим позам Live Link
@param NewGlobalScale Глобальный масштаб.

`` /Script/PerformanceCaptureWorkflowRuntime.PCapPropComponent:SetGlobalScale ``

## `` PCapPropComponent:SetLiveLinkSubject ``

Задать субъект Live Link, используемый этим компонентом объекта окружения.
@param Название субъекта Live Link

`` /Script/PerformanceCaptureWorkflowRuntime.PCapPropComponent:SetLiveLinkSubject ``

## `` PCapPropComponent:SetOffsetTransform ``

Обновить смещение локального пространства до позы Live Link этого объекта окружения.
@param NewOffset Преобразование смещения.

`` /Script/PerformanceCaptureWorkflowRuntime.PCapPropComponent:SetOffsetTransform ``

## `` PCapWorkflowRuntimeFunctionLibrary:GetChainEndBone ``

Возвращает название кости в конце указанной цепочки.

`` /Script/PerformanceCaptureWorkflowRuntime.PCapWorkflowRuntimeFunctionLibrary:GetChainEndBone ``

## `` PCapWorkflowRuntimeFunctionLibrary:GetChainFromBone ``

Возвращает первую цепочку, составляющей которой является указанное название кости.

`` /Script/PerformanceCaptureWorkflowRuntime.PCapWorkflowRuntimeFunctionLibrary:GetChainFromBone ``

## `` PCapWorkflowRuntimeFunctionLibrary:GetChainPair ``

Получить соответствующую цепочку источника или цели из указанного названия цепочки.

`` /Script/PerformanceCaptureWorkflowRuntime.PCapWorkflowRuntimeFunctionLibrary:GetChainPair ``

## `` PCapWorkflowRuntimeFunctionLibrary:GetChainStartBone ``

Возвращает название кости в начале указанной цепочки.

`` /Script/PerformanceCaptureWorkflowRuntime.PCapWorkflowRuntimeFunctionLibrary:GetChainStartBone ``

## `` PCapWorkflowRuntimeFunctionLibrary:GetRetargetChains ``

Получить все цепочки в указанном ресурсе IKRig.

`` /Script/PerformanceCaptureWorkflowRuntime.PCapWorkflowRuntimeFunctionLibrary:GetRetargetChains ``

## `` PCapWorkflowRuntimeFunctionLibrary:GetSourceRig ``

Получить ИК каркаса источника из ресурса IKRetargeter.

`` /Script/PerformanceCaptureWorkflowRuntime.PCapWorkflowRuntimeFunctionLibrary:GetSourceRig ``

## `` PCapWorkflowRuntimeFunctionLibrary:GetTargetRig ``

Получить ИК каркаса цели из ресурса IKRetargeter.

`` /Script/PerformanceCaptureWorkflowRuntime.PCapWorkflowRuntimeFunctionLibrary:GetTargetRig ``

