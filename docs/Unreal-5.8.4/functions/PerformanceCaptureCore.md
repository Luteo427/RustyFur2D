# PerformanceCaptureCore

[Все модули](README.md)

## `` CaptureCharacter:GetCustomRetargetProfile ``

Получить настраиваемый профиль переноса.
@return Текущий настраиваемый профиль переноса.

`` /Script/PerformanceCaptureCore.CaptureCharacter:GetCustomRetargetProfile ``

## `` CaptureCharacter:GetRetargetComponent ``

Вернуть компонент перенаправления

`` /Script/PerformanceCaptureCore.CaptureCharacter:GetRetargetComponent ``

## `` CaptureCharacter:SetCustomRetargetProfile ``

Установить настраиваемый профиль переноса.
@param InProfile Новый настраиваемый профиль переноса.

`` /Script/PerformanceCaptureCore.CaptureCharacter:SetCustomRetargetProfile ``

## `` CaptureCharacter:SetForceAllSkeletalMeshesToFollowLeader ``

Привязать все скелетные сетки к управляемой скелетной сетке.
@param InFollowLeader Новое логическое значение.

`` /Script/PerformanceCaptureCore.CaptureCharacter:SetForceAllSkeletalMeshesToFollowLeader ``

## `` CaptureCharacter:SetRetargetAsset ``

Задать ресурс переноса.
@param InRetargetAsset Новый ресурс IKRetarget.

`` /Script/PerformanceCaptureCore.CaptureCharacter:SetRetargetAsset ``

## `` CaptureCharacter:SetSourcePerformer ``

Задать актора CapturePerformer источника.
@param InPerformer Новый исполнитель.

`` /Script/PerformanceCaptureCore.CaptureCharacter:SetSourcePerformer ``

## `` CapturePerformer:GetEvaluateLiveLinkData ``

Получить состояние оценки данных LiveLink. True = анимация обновляется.
@return логическое выражение — данные LiveLink оцениваются.

`` /Script/PerformanceCaptureCore.CapturePerformer:GetEvaluateLiveLinkData ``

## `` CapturePerformer:GetLiveLinkSubject ``

Получить название субъекта LiveLink.
@return Текущий субъект LiveLink FLiveLinkSubjectName.

`` /Script/PerformanceCaptureCore.CapturePerformer:GetLiveLinkSubject ``

## `` CapturePerformer:SetEvaluateLiveLinkData ``

Задать данные LiveLink для обновления позы скелетной сетки.
@param bEvaluateLinkLink Двигать или останавливать скелетную сетку с учётом данных субъекта LiveLink.

`` /Script/PerformanceCaptureCore.CapturePerformer:SetEvaluateLiveLinkData ``

## `` CapturePerformer:SetLiveLinkSubject ``

Задать название субъекта LiveLink. Субъект должен иметь тип роли анимации.
@param Subject Новый субъект LiveLink.

`` /Script/PerformanceCaptureCore.CapturePerformer:SetLiveLinkSubject ``

## `` CapturePerformer:SetMocapMesh ``

Задать ресурс скелетной сетки корневой скелетной сетки.
@param MocapMesh Новый ресурс скелетной сетки.

`` /Script/PerformanceCaptureCore.CapturePerformer:SetMocapMesh ``

## `` PerformerComponent:GetEvaluateLiveLinkData ``

Получить состояние расчёта LiveLink. Субъект должен иметь тип роли анимации.
@return логическое выражение — рассчитываемые данные LiveLink.

`` /Script/PerformanceCaptureCore.PerformerComponent:GetEvaluateLiveLinkData ``

## `` PerformerComponent:GetLiveLinkSubject ``

Получить название субъекта LiveLink.
@return Текущий субъект LiveLink FLiveLinkSubjectName.

`` /Script/PerformanceCaptureCore.PerformerComponent:GetLiveLinkSubject ``

## `` PerformerComponent:SetControlledMesh ``

Установить контролируемый компонент скелетной сетки. Должен быть участником актора, ответственного за этот компонент.
@param SkeletalMesh Новая скелетная сетка.
@return Возвращает логическое значение, указывающее статус успешного применения заданного компонента скелетной сетки.

`` /Script/PerformanceCaptureCore.PerformerComponent:SetControlledMesh ``

## `` PerformerComponent:SetEvaluateLiveLinkData ``

Задать данные LiveLink для обновления позы скелетной сетки.
@param bEvaluateLinkLink Двигать или останавливать скелетную сетку с учётом данных субъекта LiveLink.

`` /Script/PerformanceCaptureCore.PerformerComponent:SetEvaluateLiveLinkData ``

## `` PerformerComponent:SetForceMeshesFollowLeader ``

Задаёт переменную bForceOtherMeshesToFollowControlledMesh. При изменении будет повторно инициализирована анимация.
@param bInBool D Установить следование всех остальных скелетных сеток в акторе-владельце за позой управляемой скелетной сетки

`` /Script/PerformanceCaptureCore.PerformerComponent:SetForceMeshesFollowLeader ``

## `` PerformerComponent:SetLiveLinkSubject ``

Задать название субъекта LiveLink. Субъект должен иметь тип роли анимации.
@param Subject Новый субъект LiveLink.

`` /Script/PerformanceCaptureCore.PerformerComponent:SetLiveLinkSubject ``

## `` RetargetComponent:GetCustomRetargetProfile ``

Получить профиль переноса
@return Текущий настраиваемый профиль переноса.

`` /Script/PerformanceCaptureCore.RetargetComponent:GetCustomRetargetProfile ``

## `` RetargetComponent:SetControlledMesh ``

Задать управляемую скелетную сетку.
@param InControlledMesh Новый компонент управляемой скелетной сетки.

`` /Script/PerformanceCaptureCore.RetargetComponent:SetControlledMesh ``

## `` RetargetComponent:SetCustomRetargetProfile ``

Установить настраиваемый профиль переноса.
@param InProfile Новый настраиваемый профиль переноса.

`` /Script/PerformanceCaptureCore.RetargetComponent:SetCustomRetargetProfile ``

## `` RetargetComponent:SetForceMeshesFollowLeader ``

Задаёт переменную bForceOtherMeshesToFollowControlledMesh. При изменении будет повторно инициализирована анимация.
@param bInBool Установить следование всех остальных скелетных сеток в акторе-владельце за позой управляемой скелетной сетки

`` /Script/PerformanceCaptureCore.RetargetComponent:SetForceMeshesFollowLeader ``

## `` RetargetComponent:SetRetargetAsset ``

Задать ресурс переноса.
@param InRetargetAsset Новый ресурс IKRetarget.

`` /Script/PerformanceCaptureCore.RetargetComponent:SetRetargetAsset ``

## `` RetargetComponent:SetSourcePerformer ``

Задать актор CapturePerformer источника.
@param InPerformer Новый исполнитель.

`` /Script/PerformanceCaptureCore.RetargetComponent:SetSourcePerformer ``

## `` RetargetComponent:SetSourcePerformerMesh ``

Задать сетку исполнителя источника.
@param InPerformerMesh Новая скелетная сетка источника.

`` /Script/PerformanceCaptureCore.RetargetComponent:SetSourcePerformerMesh ``

