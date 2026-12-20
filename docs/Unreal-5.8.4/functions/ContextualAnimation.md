# ContextualAnimation

[Все модули](README.md)

## `` ContextualAnimActorInterface:RefreshEditorPreview ``

Вызывается из редактора CAS на акторе предпросмотра после появления. Позволяет дать актору возможность запуска логики конкретной игры, чтобы он использовался как актор предпросмотра в редакторе CAS

`` /Script/ContextualAnimation.ContextualAnimActorInterface:RefreshEditorPreview ``

## `` ContextualAnimSceneActorComponent:OnJoinedScene ``

Вызывается, когда актор-владелец этого компонента присоединяется к сцене

`` /Script/ContextualAnimation.ContextualAnimSceneActorComponent:OnJoinedScene ``

## `` ContextualAnimSceneActorComponent:OnLeftScene ``

Вызывается из экземпляра сцены, когда актор-владелец этого компонента покидает сцену

`` /Script/ContextualAnimation.ContextualAnimSceneActorComponent:OnLeftScene ``

## `` ContextualAnimSceneActorComponent:OnTickPose ``

Событие вызывается непосредственно перед подачей сеткой владельца такта для позы, когда в экземпляре сцены требуются цели ИК.
Функция использовалась для обновления целей ИК перед тем как они понадобятся анимации

`` /Script/ContextualAnimation.ContextualAnimSceneActorComponent:OnTickPose ``

## `` ContextualAnimSceneAsset:BP_FindAnimationForRole ``

Интерфейс Blueprint

`` /Script/ContextualAnimation.ContextualAnimSceneAsset:BP_FindAnimationForRole ``

## `` ContextualAnimSceneAsset:Query ``

@TODO: сохраняется временно, чтобы не нарушать существующий контент. В будущем это будет удаляться.

`` /Script/ContextualAnimation.ContextualAnimSceneAsset:Query ``

## `` ContextualAnimUtilities:BP_Montage_GetSectionStartAndEndTime ``

Интерфейс Blueprint монтажа

`` /Script/ContextualAnimation.ContextualAnimUtilities:BP_Montage_GetSectionStartAndEndTime ``

## `` ContextualAnimUtilities:BP_SceneBindingContext_MakeFromActor ``

Интерфейс Blueprint FContextualAnimSceneBindingContext

`` /Script/ContextualAnimation.ContextualAnimUtilities:BP_SceneBindingContext_MakeFromActor ``

## `` ContextualAnimUtilities:BP_SceneBinding_GetActor ``

Интерфейс Blueprint FContextualAnimSceneBinding

`` /Script/ContextualAnimation.ContextualAnimUtilities:BP_SceneBinding_GetActor ``

