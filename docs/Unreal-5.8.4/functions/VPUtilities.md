# VPUtilities

[Все модули](README.md)

## `` FullScreenUserWidgetActor:GetUserWidget ``

Получить указатель на внутренний виджет пользователя

`` /Script/VPUtilities.FullScreenUserWidgetActor:GetUserWidget ``

## `` VPAssetThumbnailWrapperWidget:GetEditorAssetWidget ``

Получает виджет, используемый для отображения в редакторе. Возвращает nullptr в сборках, не предназначенных для редактора.
Данный тип необходимо приводить к UAssetThumbnailWidget вручную (из-за ограничений инструмента заголовков Unreal).

`` /Script/VPUtilities.VPAssetThumbnailWrapperWidget:GetEditorAssetWidget ``

## `` VPAssetThumbnailWrapperWidget:SetAsset ``

Устанавливает ресурс для отображения. Не оказывает влияния в сборках, не предназначенных для редактора.

`` /Script/VPUtilities.VPAssetThumbnailWrapperWidget:SetAsset ``

## `` VPAssetThumbnailWrapperWidget:SetAssetByObject ``

Устанавливает ресурс для отображения. Не оказывает влияния в сборках, не предназначенных для редактора.

`` /Script/VPUtilities.VPAssetThumbnailWrapperWidget:SetAssetByObject ``

## `` VPAssetThumbnailWrapperWidget:SetDisplayMode ``

Задаёт режим отображения. Оказывает влияние только в сборках, предназначенных для редактора, поскольку упакованные игры всегда отображаются в режиме FallbackImage.

`` /Script/VPUtilities.VPAssetThumbnailWrapperWidget:SetDisplayMode ``

## `` VPAssetThumbnailWrapperWidget:SetEditorThumbnailResolution ``

Устанавливает разрешение миниатюры редактора.

`` /Script/VPUtilities.VPAssetThumbnailWrapperWidget:SetEditorThumbnailResolution ``

## `` VPAssetThumbnailWrapperWidget:SetFallbackBrush ``

Устанавливает запасное изображение для отображения.

`` /Script/VPUtilities.VPAssetThumbnailWrapperWidget:SetFallbackBrush ``

## `` VPBlueprintLibrary:EditorRedo ``

Запустить повтор UnrealEd

`` /Script/VPUtilities.VPBlueprintLibrary:EditorRedo ``

## `` VPBlueprintLibrary:EditorUndo ``

Запустить отмену UnrealEd

`` /Script/VPUtilities.VPBlueprintLibrary:EditorUndo ``

## `` VPBlueprintLibrary:GetEditorViewportTransform ``

Получить местоположение камеры в двухмерном окне просмотра

`` /Script/VPUtilities.VPBlueprintLibrary:GetEditorViewportTransform ``

## `` VPBlueprintLibrary:GetEditorWorld ``

Обёртка вокруг UUnrealEditorSubsystem::GetEditorWorld.
Используется, поскольку доступ к подсистеме возможен только для актора утилиты редактора.

`` /Script/VPUtilities.VPBlueprintLibrary:GetEditorWorld ``

## `` VPBlueprintLibrary:GetVirtualProductionRole ``

Роль (роли) машины в контексте виртуального производства.

`` /Script/VPUtilities.VPBlueprintLibrary:GetVirtualProductionRole ``

## `` VPBlueprintLibrary:JumpToBookmarkInLevelEditor ``

Перейти к закладке «Виртуальное производство»

`` /Script/VPUtilities.VPBlueprintLibrary:JumpToBookmarkInLevelEditor ``

## `` VPBlueprintLibrary:Refresh3DEditorViewport ``

Обновить окно 3D-просмотра рабочего стола, чтобы оно отображало изменения, даже если не установлено значение \'Realtime\'

`` /Script/VPUtilities.VPBlueprintLibrary:Refresh3DEditorViewport ``

## `` VPBlueprintLibrary:SortActorsByName ``

Сортировка акторов по меткам

`` /Script/VPUtilities.VPBlueprintLibrary:SortActorsByName ``

## `` VPBlueprintLibrary:SortVPBookmarkActorsByTimestamp ``

Сортировать VPBookmarkActors по параметру Timestamp

`` /Script/VPUtilities.VPBlueprintLibrary:SortVPBookmarkActorsByTimestamp ``

## `` VPBlueprintLibrary:SpawnBookmarkAtCurrentLevelEditorPosition ``

Создать закладку "Виртуальное производство"

`` /Script/VPUtilities.VPBlueprintLibrary:SpawnBookmarkAtCurrentLevelEditorPosition ``

## `` VPBlueprintLibrary:SpawnVPTickableActor ``

Создать выбираемого актора виртуального производства

`` /Script/VPUtilities.VPBlueprintLibrary:SpawnVPTickableActor ``

## `` VPBookmarkActor:CaptureSnapshot ``

Обновить SnapshotTexture, записанную с помощью SceneCaptureComponent

`` /Script/VPUtilities.VPBookmarkActor:CaptureSnapshot ``

## `` VPBookmarkActor:OnActorDroppedFromCarry_Implementation ``

События интерфейса VPInteraction

`` /Script/VPUtilities.VPBookmarkActor:OnActorDroppedFromCarry_Implementation ``

## `` VPBookmarkActor:OnBookmarkActivation_Implementation ``

События интерфейса VPBookmark

`` /Script/VPUtilities.VPBookmarkActor:OnBookmarkActivation_Implementation ``

## `` VPBookmarkActor:UpdateBookmarkColor ``

Обновить цвет сетки и переменную BookmarkColor. Предназначено для использования при многопользовательской инициализации

`` /Script/VPUtilities.VPBookmarkActor:UpdateBookmarkColor ``

## `` VPBookmarkActor:UpdateTimestamp ``

Обновить свойство Timestamp, используя текущее время

`` /Script/VPUtilities.VPBookmarkActor:UpdateTimestamp ``

## `` VPRenderingBlueprintLibrary:GenerateSceneViewExtensionIsActiveFunctorForViewportType ``

Возвращает функтор для активации расширения представления сцены, если FViewport в SceneViewExtensionContext имеет выборочное значение:
- PIE
- SIE
- Активный элемент редактора
- Первичный элемент игры
Если ничего из вышеперечисленного не применяется, мнение об активации расширения представления сцены не формируется.

`` /Script/VPUtilities.VPRenderingBlueprintLibrary:GenerateSceneViewExtensionIsActiveFunctorForViewportType ``

## `` VPRootActor:GetCineCameraActor ``

Получить текущую камеру, используемую виртуальным производством.

`` /Script/VPUtilities.VPRootActor:GetCineCameraActor ``

## `` VPViewportTickableActorBase:EditorLockLocation ``

Устанавливает переменную LockLocation для отключения перемещения с графического ориентира переноса

`` /Script/VPUtilities.VPViewportTickableActorBase:EditorLockLocation ``

