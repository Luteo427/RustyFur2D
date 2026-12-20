# Blutility

[Все модули](README.md)

## `` ActorActionUtility:GetSupportedClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` UClass* ``.

Категория — Assets.

Флаги — RequiredAPI, Event, Public, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

`` /Script/Blutility.ActorActionUtility:GetSupportedClass ``

## `` ActorActionUtility:GetSupportedClasses ``

Получает статически определённые поддерживаемые классы. Эти классы используются как первичный фильтр
при определении возможности использования данного действия утилиты ресурса на ресурсе.

Результат — `` TArray<TSoftClassPtr<UObject> > ``.

Категория — Assets.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Blutility.ActorActionUtility:GetSupportedClasses ``

## `` AssetActionUtility:GetSupportedClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` UClass* ``.

Категория — Assets.

Флаги — RequiredAPI, Event, Public, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

`` /Script/Blutility.AssetActionUtility:GetSupportedClass ``

## `` AssetActionUtility:GetSupportedClasses ``

Получает статически определённые поддерживаемые классы. Эти классы используются как первичный фильтр
при определении возможности использования данного действия утилиты ресурса на ресурсе.

Результат — `` TArray<TSoftClassPtr<UObject> > ``.

Категория — Assets.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Blutility.AssetActionUtility:GetSupportedClasses ``

## `` AssetActionUtility:IsActionForBlueprints ``

Возвращает информацию о том, предназначено ли это действие для работы только со схемами Blueprint (true) или со всеми ресурсами (false).
Если true, то GetSupportedClass() рассматривается как фильтр для родительского класса выбранных ресурсов схем.
@note Возвращает значение bIsActionForBlueprints по умолчанию.

Результат — `` bool ``.

Категория — Assets.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

`` /Script/Blutility.AssetActionUtility:IsActionForBlueprints ``

## `` AsyncCaptureScene:CaptureSceneAsync ``

В метаданных движка назначение этой функции не описано.

Результат — `` UAsyncCaptureScene* ``.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ViewCamera `` | `` UCameraComponent* `` | — | — |
| `` SceneCaptureClass `` | `` TSubclassOf<ASceneCapture2D> `` | — | — |
| `` ResX `` | `` int32 `` | — | — |
| `` ResY `` | `` int32 `` | — | — |

`` /Script/Blutility.AsyncCaptureScene:CaptureSceneAsync ``

## `` AsyncCaptureScene:CaptureSceneWithWarmupAsync ``

В метаданных движка назначение этой функции не описано.

Результат — `` UAsyncCaptureScene* ``.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ViewCamera `` | `` UCameraComponent* `` | — | — |
| `` SceneCaptureClass `` | `` TSubclassOf<ASceneCapture2D> `` | — | — |
| `` ResX `` | `` int32 `` | — | — |
| `` ResY `` | `` int32 `` | — | — |
| `` WarmUpFrames `` | `` int32 `` | — | — |

`` /Script/Blutility.AsyncCaptureScene:CaptureSceneWithWarmupAsync ``

## `` AsyncDelayComplete__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/Blutility.AsyncDelayComplete__DelegateSignature ``

## `` AsyncEditorDelay:AsyncEditorDelay ``

В метаданных движка назначение этой функции не описано.

Результат — `` UAsyncEditorDelay* ``.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Seconds `` | `` float `` | — | — |
| `` MinimumFrames `` | `` int32 `` | — | `` 30 `` |

`` /Script/Blutility.AsyncEditorDelay:AsyncEditorDelay ``

## `` AsyncEditorOpenMapAndFocusActor:AsyncEditorOpenMapAndFocusActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` UAsyncEditorOpenMapAndFocusActor* ``.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Map `` | `` FSoftObjectPath `` | — | — |
| `` FocusActorName `` | `` FString `` | — | — |

`` /Script/Blutility.AsyncEditorOpenMapAndFocusActor:AsyncEditorOpenMapAndFocusActor ``

## `` AsyncEditorWaitForGameWorld:AsyncWaitForGameWorld ``

В метаданных движка назначение этой функции не описано.

Результат — `` UAsyncEditorWaitForGameWorld* ``.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | — | `` 0 `` |
| `` Server `` | `` bool `` | — | `` false `` |

`` /Script/Blutility.AsyncEditorWaitForGameWorld:AsyncWaitForGameWorld ``

## `` AsyncEditorWaitForGameWorldEvent__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |

`` /Script/Blutility.AsyncEditorWaitForGameWorldEvent__DelegateSignature ``

## `` AsyncImageExport:ExportImageAsync ``

В метаданных движка назначение этой функции не описано.

Результат — `` UAsyncImageExport* ``.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Texture `` | `` UTexture* `` | — | — |
| `` OutputFile `` | `` FString `` | — | — |
| `` Quality `` | `` int32 `` | — | `` 100 `` |

`` /Script/Blutility.AsyncImageExport:ExportImageAsync ``

## `` AsyncRegisterAndExecuteTask:RegisterAndExecuteTask ``

В метаданных движка назначение этой функции не описано.

Результат — `` UAsyncRegisterAndExecuteTask* ``.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Task `` | `` UEditorUtilityTask* `` | — | — |
| `` OptionalParentTask `` | `` UEditorUtilityTask* `` | — | `` None `` |

`` /Script/Blutility.AsyncRegisterAndExecuteTask:RegisterAndExecuteTask ``

## `` EditorUtilityActor:GetInputComponent ``

Возвращает текущее значение InputComponent для этого актора утилиты. Принимает значение NULL, если для bReceivesEditorInput не установлено значение true.

Результат — `` UInputComponent* ``.

Категория — Input|Editor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Blutility.EditorUtilityActor:GetInputComponent ``

## `` EditorUtilityActor:GetReceivesEditorInput ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Input|Editor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Blutility.EditorUtilityActor:GetReceivesEditorInput ``

## `` EditorUtilityActor:Run ``

Стандартная функция для исполнения

Результат — `` void ``.

Категория — Editor.

Флаги — RequiredAPI, Event, Public, BlueprintCallable, BlueprintEvent.

`` /Script/Blutility.EditorUtilityActor:Run ``

## `` EditorUtilityActor:SetReceivesEditorInput ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Input|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInValue `` | `` bool `` | — | — |

`` /Script/Blutility.EditorUtilityActor:SetReceivesEditorInput ``

## `` EditorUtilityDialogLibrary:CreateEditorUtilityDialogWidget ``

Создаёт и инициализирует виджет диалога без его отображения. Задайте данные, затем передайте в «Показать модальное/немодальное окно (экземпляр)».

Результат — `` UEditorUtilityDialogWidget* ``.

Категория — Editor Utility|Dialog.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WidgetClass `` | `` TSubclassOf<UEditorUtilityDialogWidget> `` | — | — |

`` /Script/Blutility.EditorUtilityDialogLibrary:CreateEditorUtilityDialogWidget ``

## `` EditorUtilityDialogLibrary:ShowEditorUtilityDialog ``

Создаёт виджет диалогового окна утилиты редактора в качестве немодального окна. Возвращает значение немедленно. OnClosed срабатывает при отклонении.

Результат — `` UEditorUtilityDialogWidget* ``.

Категория — Editor Utility|Dialog.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WidgetClass `` | `` TSubclassOf<UEditorUtilityDialogWidget> `` | — | — |
| `` OnClosed `` | `` FOnEditorUtilityDialogClosed `` | out, reference, const | — |
| `` Title `` | `` FText `` | — | — |
| `` ButtonLayout `` | `` TEnumAsByte<EAppMsgType::Type> `` | — | `` OkCancel `` |
| `` Size `` | `` FVector2D `` | — | — |

`` /Script/Blutility.EditorUtilityDialogLibrary:ShowEditorUtilityDialog ``

## `` EditorUtilityDialogLibrary:ShowEditorUtilityDialogInstance ``

Показывает предварительно созданный виджет диалогового окна утилиты редактора как немодальное окно.

Результат — `` void ``.

Категория — Editor Utility|Dialog.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WidgetInstance `` | `` UEditorUtilityDialogWidget* `` | — | — |
| `` OnClosed `` | `` FOnEditorUtilityDialogClosed `` | out, reference, const | — |
| `` Title `` | `` FText `` | — | — |
| `` ButtonLayout `` | `` TEnumAsByte<EAppMsgType::Type> `` | — | `` OkCancel `` |
| `` Size `` | `` FVector2D `` | — | — |

`` /Script/Blutility.EditorUtilityDialogLibrary:ShowEditorUtilityDialogInstance ``

## `` EditorUtilityDialogLibrary:ShowModalEditorUtilityDialog ``

Создаёт виджет диалогового окна утилиты редактора и показывает его как модальное окно. Блокирует до отклонения.

Результат — `` FEditorUtilityDialogResult ``.

Категория — Editor Utility|Dialog.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WidgetClass `` | `` TSubclassOf<UEditorUtilityDialogWidget> `` | — | — |
| `` Title `` | `` FText `` | — | — |
| `` ButtonLayout `` | `` TEnumAsByte<EAppMsgType::Type> `` | — | `` OkCancel `` |
| `` Size `` | `` FVector2D `` | — | — |

`` /Script/Blutility.EditorUtilityDialogLibrary:ShowModalEditorUtilityDialog ``

## `` EditorUtilityDialogLibrary:ShowModalEditorUtilityDialogInstance ``

Показывает предварительно созданный виджет диалогового окна утилиты редактора как модальное окно.

Результат — `` FEditorUtilityDialogResult ``.

Категория — Editor Utility|Dialog.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WidgetInstance `` | `` UEditorUtilityDialogWidget* `` | — | — |
| `` Title `` | `` FText `` | — | — |
| `` ButtonLayout `` | `` TEnumAsByte<EAppMsgType::Type> `` | — | `` OkCancel `` |
| `` Size `` | `` FVector2D `` | — | — |

`` /Script/Blutility.EditorUtilityDialogLibrary:ShowModalEditorUtilityDialogInstance ``

## `` EditorUtilityDialogWidget:CloseDialog ``

Программно закрыть это диалоговое окно с определённым результатом.

Результат — `` void ``.

Категория — Dialog.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Result `` | `` TEnumAsByte<EAppReturnType::Type> `` | — | — |

`` /Script/Blutility.EditorUtilityDialogWidget:CloseDialog ``

## `` EditorUtilityDialogWidget:OnDialogButtonPressed ``

Вызывается при ЛЮБОМ нажатии кнопки. Универсальная альтернатива для событий подтверждения и отмены диалогового окна.

Результат — `` void ``.

Категория — Dialog|Events.

Флаги — Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Result `` | `` TEnumAsByte<EAppReturnType::Type> `` | — | — |

`` /Script/Blutility.EditorUtilityDialogWidget:OnDialogButtonPressed ``

## `` EditorUtilityDialogWidget:OnDialogCancelled ``

Вызывается, когда пользователь нажимает "Отмена", "Нет" или закрывает окно с помощью кнопки X. Срабатывает перед закрытием.

Результат — `` void ``.

Категория — Dialog|Events.

Флаги — Event, Public, BlueprintEvent.

`` /Script/Blutility.EditorUtilityDialogWidget:OnDialogCancelled ``

## `` EditorUtilityDialogWidget:OnDialogConfirmed ``

Вызывается, когда пользователь нажимает положительную кнопку ("ОК", "Да" и т. д.). Срабатывает перед закрытием.

Результат — `` void ``.

Категория — Dialog|Events.

Флаги — Event, Public, BlueprintEvent.

`` /Script/Blutility.EditorUtilityDialogWidget:OnDialogConfirmed ``

## `` EditorUtilityDialogWidget:OnDialogOpened ``

Вызывается после создания виджета, перед тем, как диалоговое окно станет видимым. Инициализировать состояние здесь.

Результат — `` void ``.

Категория — Dialog|Events.

Флаги — Event, Public, BlueprintEvent.

`` /Script/Blutility.EditorUtilityDialogWidget:OnDialogOpened ``

## `` EditorUtilityLibrary:AddSourceWidget ``

Создать новый виджет и добавить его в конкретное дерево виджетов схемы создания виджетов

@param WidgetBlueprint Схема создания виджетов, в которую добавляются виджеты
@param WidgetClass Класс виджета, добавляемый в схему создания виджетов
@param WidgetName Название, присваиваемое новому виджету
@param WidgetParentName Название существующего виджета, которое получит новый виджет. Должен быть существующим виджетом панели или никаким, если дерево виджетов пусто и новый виджет станет RootWidget.

@return Виджет, созданный и добавленный в схему создания виджетов

Результат — `` UWidget* ``.

Категория — Editor Scripting | Widget Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WidgetBlueprint `` | `` UWidgetBlueprint* `` | — | — |
| `` WidgetClass `` | `` TSubclassOf<UWidget> `` | — | — |
| `` WidgetName `` | `` FName `` | — | — |
| `` WidgetParentName `` | `` FName `` | — | — |

`` /Script/Blutility.EditorUtilityLibrary:AddSourceWidget ``

## `` EditorUtilityLibrary:CastToWidgetBlueprint ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Widget Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |
| `` Branches `` | `` ECastToWidgetBlueprintCases `` | out | — |
| `` AsWidgetBlueprint `` | `` UWidgetBlueprint* `` | out | — |

`` /Script/Blutility.EditorUtilityLibrary:CastToWidgetBlueprint ``

## `` EditorUtilityLibrary:ConvertToEditorUtilityWidget ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Content Browser.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WidgetBP `` | `` UWidgetBlueprint* `` | — | — |

`` /Script/Blutility.EditorUtilityLibrary:ConvertToEditorUtilityWidget ``

## `` EditorUtilityLibrary:FindSourceWidgetByName ``

Ищет виджет с указанным именем в иерархии виджетов схемы

Результат — `` UWidget* ``.

Категория — Editor Scripting | Widget Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WidgetBlueprint `` | `` UWidgetBlueprint* `` | — | — |
| `` WidgetName `` | `` FName `` | — | — |

`` /Script/Blutility.EditorUtilityLibrary:FindSourceWidgetByName ``

## `` EditorUtilityLibrary:GetActorReference ``

Пытается найти актор, указанный в PathToActor в текущем мире редактора
@param        PathToActor     путь к актору (например, PersistentLevel.PlayerStart)
@return       Ссылка на актор, или отсутствующее значение, если ссылка не найдена.

Результат — `` AActor* ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PathToActor `` | `` FString `` | — | — |

`` /Script/Blutility.EditorUtilityLibrary:GetActorReference ``

## `` EditorUtilityLibrary:GetCurrentContentBrowserItemPath ``

Получает текущий путь к каталогу ресурсов, если он открыт, независимо от того, внутренний он или виртуальный.

Результат — `` FContentBrowserItemPath ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure, EditorOnly.

`` /Script/Blutility.EditorUtilityLibrary:GetCurrentContentBrowserItemPath ``

## `` EditorUtilityLibrary:GetCurrentContentBrowserPath ``

Пытается получить путь к активному каталогу ресурсов, возвращает значение false, если активного каталога ресурсов нет
или если это был виртуальный путь
@param       OutPath Возвращённый путь, если он успешно найден
@return      Путь был успешно возвращён или нет

Результат — `` bool ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutPath `` | `` FString `` | out | — |

`` /Script/Blutility.EditorUtilityLibrary:GetCurrentContentBrowserPath ``

## `` EditorUtilityLibrary:GetSelectedAssetData ``

Получает набор выбранных сейчас данных ресурсов

Результат — `` TArray<FAssetData> ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

`` /Script/Blutility.EditorUtilityLibrary:GetSelectedAssetData ``

## `` EditorUtilityLibrary:GetSelectedAssets ``

Получает набор выбранных сейчас ресурсов

Результат — `` TArray<UObject*> ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

`` /Script/Blutility.EditorUtilityLibrary:GetSelectedAssets ``

## `` EditorUtilityLibrary:GetSelectedAssetsOfClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<UObject*> ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetClass `` | `` UClass* `` | — | — |

`` /Script/Blutility.EditorUtilityLibrary:GetSelectedAssetsOfClass ``

## `` EditorUtilityLibrary:GetSelectedBlueprintClasses ``

Получает набор выбранных сейчас классов

Результат — `` TArray<UClass*> ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

`` /Script/Blutility.EditorUtilityLibrary:GetSelectedBlueprintClasses ``

## `` EditorUtilityLibrary:GetSelectedFolderPaths ``

Получает путь к выбранной в данный момент папке в каталоге ресурсов.

Результат — `` TArray<FString> ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure, EditorOnly.

`` /Script/Blutility.EditorUtilityLibrary:GetSelectedFolderPaths ``

## `` EditorUtilityLibrary:GetSelectedPathViewFolderPaths ``

Возвращает папки, выбранные при просмотре пути для каталога ресурсов

Результат — `` TArray<FString> ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure, EditorOnly.

`` /Script/Blutility.EditorUtilityLibrary:GetSelectedPathViewFolderPaths ``

## `` EditorUtilityLibrary:GetSelectionBounds ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Origin `` | `` FVector `` | out | — |
| `` BoxExtent `` | `` FVector `` | out | — |
| `` SphereRadius `` | `` float `` | out | — |

`` /Script/Blutility.EditorUtilityLibrary:GetSelectionBounds ``

## `` EditorUtilityLibrary:GetSelectionSet ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<AActor*> ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

`` /Script/Blutility.EditorUtilityLibrary:GetSelectionSet ``

## `` EditorUtilityLibrary:RenameAsset ``

Переименовывает ресурс (не может перемещать папки)

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | — | — |
| `` NewName `` | `` FString `` | — | — |

`` /Script/Blutility.EditorUtilityLibrary:RenameAsset ``

## `` EditorUtilityLibrary:SyncBrowserToFolders ``

Синхронизировать Каталог ресурсов с данными папками
@param       FolderList      Список путей к папкам, синхронизируемым с Каталогом ресурсов

Результат — `` void ``.

Категория — Editor Scripting | Content Browser.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FolderList `` | `` TArray<FString> `` | out, reference, const | — |

`` /Script/Blutility.EditorUtilityLibrary:SyncBrowserToFolders ``

## `` EditorUtilityObject:Run ``

Стандартная функция для исполнения

Результат — `` void ``.

Категория — Editor.

Флаги — RequiredAPI, Event, Public, BlueprintCallable, BlueprintEvent.

`` /Script/Blutility.EditorUtilityObject:Run ``

## `` EditorUtilitySubsystem:CanRun ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | — | — |

`` /Script/Blutility.EditorUtilitySubsystem:CanRun ``

## `` EditorUtilitySubsystem:CloseTabByID ``

Получив идентификатор вкладки, попытаться найти и закрыть существующую вкладку. Возвращает true, если найдена вкладка для закрытия.

Результат — `` bool ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewTabID `` | `` FName `` | — | — |

`` /Script/Blutility.EditorUtilitySubsystem:CloseTabByID ``

## `` EditorUtilitySubsystem:DoesTabExist ``

Получив идентификатор вкладки, попытаться найти существующую вкладку. Возвращает true, если найдена вкладка.

Результат — `` bool ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewTabID `` | `` FName `` | — | — |

`` /Script/Blutility.EditorUtilitySubsystem:DoesTabExist ``

## `` EditorUtilitySubsystem:FindUtilityWidgetFromBlueprint ``

Получить создаваемый виджет из схемы создания виджетов утилиты редактора. Возвращает указатель null, если виджет не находится во вкладке.

Результат — `` UEditorUtilityWidget* ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBlueprint `` | `` UEditorUtilityWidgetBlueprint* `` | — | — |

`` /Script/Blutility.EditorUtilitySubsystem:FindUtilityWidgetFromBlueprint ``

## `` EditorUtilitySubsystem:GetTabIDFromBlueprint ``

Получить TabID из схемы создания виджетов утилиты редактора. Возвращает None (Нет), если виджет не находится во вкладке.

Результат — `` FName ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBlueprint `` | `` UEditorUtilityWidgetBlueprint* `` | — | — |

`` /Script/Blutility.EditorUtilitySubsystem:GetTabIDFromBlueprint ``

## `` EditorUtilitySubsystem:RegisterAndExecuteTask ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewTask `` | `` UEditorUtilityTask* `` | — | — |
| `` OptionalParentTask `` | `` UEditorUtilityTask* `` | — | `` None `` |

`` /Script/Blutility.EditorUtilitySubsystem:RegisterAndExecuteTask ``

## `` EditorUtilitySubsystem:RegisterTabAndGetID ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBlueprint `` | `` UEditorUtilityWidgetBlueprint* `` | — | — |
| `` NewTabID `` | `` FName `` | out | — |

`` /Script/Blutility.EditorUtilitySubsystem:RegisterTabAndGetID ``

## `` EditorUtilitySubsystem:RegisterTabAndGetIDGeneratedClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGeneratedWidgetBlueprint `` | `` UWidgetBlueprintGeneratedClass* `` | — | — |
| `` NewTabID `` | `` FName `` | out | — |

`` /Script/Blutility.EditorUtilitySubsystem:RegisterTabAndGetIDGeneratedClass ``

## `` EditorUtilitySubsystem:ReleaseInstanceOfAsset ``

Разрешить очистить от объекта запуска

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | — | — |

`` /Script/Blutility.EditorUtilitySubsystem:ReleaseInstanceOfAsset ``

## `` EditorUtilitySubsystem:SpawnAndRegisterTab ``

В метаданных движка назначение этой функции не описано.

Результат — `` UEditorUtilityWidget* ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBlueprint `` | `` UEditorUtilityWidgetBlueprint* `` | — | — |

`` /Script/Blutility.EditorUtilitySubsystem:SpawnAndRegisterTab ``

## `` EditorUtilitySubsystem:SpawnAndRegisterTabAndGetID ``

В метаданных движка назначение этой функции не описано.

Результат — `` UEditorUtilityWidget* ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBlueprint `` | `` UEditorUtilityWidgetBlueprint* `` | — | — |
| `` NewTabID `` | `` FName `` | out | — |

`` /Script/Blutility.EditorUtilitySubsystem:SpawnAndRegisterTabAndGetID ``

## `` EditorUtilitySubsystem:SpawnAndRegisterTabAndGetIDGeneratedClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` UEditorUtilityWidget* ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGeneratedWidgetBlueprint `` | `` UWidgetBlueprintGeneratedClass* `` | — | — |
| `` NewTabID `` | `` FName `` | out | — |

`` /Script/Blutility.EditorUtilitySubsystem:SpawnAndRegisterTabAndGetIDGeneratedClass ``

## `` EditorUtilitySubsystem:SpawnAndRegisterTabGeneratedClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` UEditorUtilityWidget* ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGeneratedWidgetBlueprint `` | `` UWidgetBlueprintGeneratedClass* `` | — | — |

`` /Script/Blutility.EditorUtilitySubsystem:SpawnAndRegisterTabGeneratedClass ``

## `` EditorUtilitySubsystem:SpawnAndRegisterTabWithId ``

В отличие от SpawnAndRegisterTabAndGetID разрешает создание вкладки, предоставляя TabID из сценариев Python или схемы

Результат — `` UEditorUtilityWidget* ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBlueprint `` | `` UEditorUtilityWidgetBlueprint* `` | — | — |
| `` InTabID `` | `` FName `` | — | — |

`` /Script/Blutility.EditorUtilitySubsystem:SpawnAndRegisterTabWithId ``

## `` EditorUtilitySubsystem:SpawnAndRegisterTabWithIdGeneratedClass ``

В отличие от SpawnAndRegisterTabAndGetID разрешает создание вкладки, предоставляя TabID из сценариев Python или схемы

Результат — `` UEditorUtilityWidget* ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGeneratedWidgetBlueprint `` | `` UWidgetBlueprintGeneratedClass* `` | — | — |
| `` InTabID `` | `` FName `` | — | — |

`` /Script/Blutility.EditorUtilitySubsystem:SpawnAndRegisterTabWithIdGeneratedClass ``

## `` EditorUtilitySubsystem:SpawnRegisteredTabByID ``

Попытаться найти соответствующий генератор вкладок и создать вкладку на основании идентификатора. Возвращает значение true, если удалось найти соответствующий генератор вкладок

Результат — `` bool ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewTabID `` | `` FName `` | — | — |

`` /Script/Blutility.EditorUtilitySubsystem:SpawnRegisteredTabByID ``

## `` EditorUtilitySubsystem:TryRun ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | — | — |

`` /Script/Blutility.EditorUtilitySubsystem:TryRun ``

## `` EditorUtilitySubsystem:TryRunClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectClass `` | `` UClass* `` | — | — |

`` /Script/Blutility.EditorUtilitySubsystem:TryRunClass ``

## `` EditorUtilitySubsystem:UnregisterTabByID ``

Получив идентификатор вкладки, попытаться закрыть и отменить регистрацию вкладки, которая была зарегистрирована в этой подсистеме

Результат — `` bool ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TabID `` | `` FName `` | — | — |

`` /Script/Blutility.EditorUtilitySubsystem:UnregisterTabByID ``

## `` EditorUtilityTask:FinishExecutingTask ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Task.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSuccess `` | `` bool `` | const | `` true `` |

`` /Script/Blutility.EditorUtilityTask:FinishExecutingTask ``

## `` EditorUtilityTask:GetTaskTitleOverride ``

В метаданных движка назначение этой функции не описано.

Результат — `` FText ``.

Категория — Task.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent, Const.

`` /Script/Blutility.EditorUtilityTask:GetTaskTitleOverride ``

## `` EditorUtilityTask:ReceiveBeginExecution ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Task.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

`` /Script/Blutility.EditorUtilityTask:ReceiveBeginExecution ``

## `` EditorUtilityTask:ReceiveCancelRequested ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Task.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent.

`` /Script/Blutility.EditorUtilityTask:ReceiveCancelRequested ``

## `` EditorUtilityTask:Run ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public.

`` /Script/Blutility.EditorUtilityTask:Run ``

## `` EditorUtilityTask:SetTaskNotificationText ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Task.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Text `` | `` FText `` | out, reference, const | — |

`` /Script/Blutility.EditorUtilityTask:SetTaskNotificationText ``

## `` EditorUtilityTask:WasCancelRequested ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Task.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Blutility.EditorUtilityTask:WasCancelRequested ``

## `` EditorUtilityWidget:FindChildWidgetByName ``

В метаданных движка назначение этой функции не описано.

Результат — `` UWidget* ``.

Категория — Editor Utility Widget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WidgetName `` | `` FName `` | — | — |

`` /Script/Blutility.EditorUtilityWidget:FindChildWidgetByName ``

## `` EditorUtilityWidget:Run ``

Действие по умолчанию вызывается при вызове виджета, когда bAutoRunDefaultAction=true (в противном случае вызов не производится)

Результат — `` void ``.

Категория — Editor.

Флаги — RequiredAPI, Event, Public, BlueprintCallable, BlueprintEvent.

`` /Script/Blutility.EditorUtilityWidget:Run ``

## `` ForEachActorIteratorSignature__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/Blutility.ForEachActorIteratorSignature__DelegateSignature ``

## `` ForEachAssetIteratorSignature__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | — | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/Blutility.ForEachAssetIteratorSignature__DelegateSignature ``

## `` GlobalEditorUtilityBase:ClearActorSelectionSet ``

Удалить все акторы из выбранного набора

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Blutility.GlobalEditorUtilityBase:ClearActorSelectionSet ``

## `` GlobalEditorUtilityBase:ForEachSelectedActor ``

Вызывает OnEachSelectedActor для каждого выбранного актора

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Blutility.GlobalEditorUtilityBase:ForEachSelectedActor ``

## `` GlobalEditorUtilityBase:ForEachSelectedAsset ``

Вызывает OnEachSelectedAsset для каждого выбранного ресурса

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Blutility.GlobalEditorUtilityBase:ForEachSelectedAsset ``

## `` GlobalEditorUtilityBase:GetActorReference ``

Пытается найти актора, указанного PathToActor в текущем редакторе мира
@param       PathToActor     Путь к актору (например, PersistentLevel.PlayerStart)
@return       Ссылка на актор, или none, если ссылка не найдена

Результат — `` AActor* ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PathToActor `` | `` FString `` | — | — |

`` /Script/Blutility.GlobalEditorUtilityBase:GetActorReference ``

## `` GlobalEditorUtilityBase:GetEditorUserSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` UEditorPerProjectUserSettings* ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/Blutility.GlobalEditorUtilityBase:GetEditorUserSettings ``

## `` GlobalEditorUtilityBase:GetSelectedAssets ``

Получает набор выбранных сейчас ресурсов

Результат — `` TArray<UObject*> ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Blutility.GlobalEditorUtilityBase:GetSelectedAssets ``

## `` GlobalEditorUtilityBase:GetSelectionBounds ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Origin `` | `` FVector `` | out | — |
| `` BoxExtent `` | `` FVector `` | out | — |
| `` SphereRadius `` | `` float `` | out | — |

`` /Script/Blutility.GlobalEditorUtilityBase:GetSelectionBounds ``

## `` GlobalEditorUtilityBase:GetSelectionSet ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<AActor*> ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Blutility.GlobalEditorUtilityBase:GetSelectionSet ``

## `` GlobalEditorUtilityBase:OnDefaultActionClicked ``

Действие по умолчанию вызывается при вызове Blutility, когда bAutoRunDefaultAction=true (в противном случае вызов не производится)

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

`` /Script/Blutility.GlobalEditorUtilityBase:OnDefaultActionClicked ``

## `` GlobalEditorUtilityBase:RenameAsset ``

Переименовывает ресурс (не может перемещать папки)

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UObject* `` | — | — |
| `` NewName `` | `` FString `` | — | — |

`` /Script/Blutility.GlobalEditorUtilityBase:RenameAsset ``

## `` GlobalEditorUtilityBase:SelectNothing ``

Не выбирает ничего в редакторе (ещё один способ очистить выделенный элемент(-ы))

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Blutility.GlobalEditorUtilityBase:SelectNothing ``

## `` GlobalEditorUtilityBase:SetActorSelectionState ``

Задать состояние выборки для выбранного актора

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` bShouldBeSelected `` | `` bool `` | — | — |

`` /Script/Blutility.GlobalEditorUtilityBase:SetActorSelectionState ``

## `` OnAsyncCaptureSceneComplete__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Texture `` | `` UTextureRenderTarget2D* `` | — | — |

`` /Script/Blutility.OnAsyncCaptureSceneComplete__DelegateSignature ``

## `` OnEditorUtilityDialogClosed__DelegateSignature ``

Delegate fired when an async (non-modal) Editor Utility Dialog is closed.

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Result `` | `` TEnumAsByte<EAppReturnType::Type> `` | — | — |
| `` WidgetInstance `` | `` UEditorUtilityDialogWidget* `` | — | — |

`` /Script/Blutility.OnEditorUtilityDialogClosed__DelegateSignature ``

## `` OnEditorUtilityPIEEvent__DelegateSignature ``

Delegate for a PIE event exposed via Editor Utility (begin, end, pause/resume, etc)

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsSimulating `` | `` bool `` | const | — |

`` /Script/Blutility.OnEditorUtilityPIEEvent__DelegateSignature ``

## `` OnEditorUtilityTaskDynamicDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Task `` | `` UEditorUtilityTask* `` | — | — |

`` /Script/Blutility.OnEditorUtilityTaskDynamicDelegate__DelegateSignature ``

## `` OnExportImageAsyncComplete__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSuccess `` | `` bool `` | — | — |

`` /Script/Blutility.OnExportImageAsyncComplete__DelegateSignature ``

## `` PlacedEditorUtilityBase:ClearActorSelectionSet ``

Удалить все акторы из выбранного набора

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Blutility.PlacedEditorUtilityBase:ClearActorSelectionSet ``

## `` PlacedEditorUtilityBase:GetActorReference ``

Пытается найти актор, указанный в PathToActor в текущем мире редактора
@param        PathToActor     путь к актору (например, PersistentLevel.PlayerStart)
@return       Ссылка на актор, или отсутствующее значение, если ссылка не найдена.

Результат — `` AActor* ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PathToActor `` | `` FString `` | — | — |

`` /Script/Blutility.PlacedEditorUtilityBase:GetActorReference ``

## `` PlacedEditorUtilityBase:GetLevelViewportCameraInfo ``

Получает информацию о положении камеры для основного окна просмотра редактора уровня.  В сборках, не предназначенных для редактора, эти значения будут обнулены

@param       CameraLocation  (вывод) Текущее местоположение камеры окна просмотра редактора уровня или ноль, если оно не обнаружено.
@param       CameraRotation  (вывод) Текущее значение вращения камеры окна просмотра редактора уровня или ноль, если оно не обнаружено.
@return      Определяет статус получения камеры для окна просмотра редактора уровня

Результат — `` bool ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CameraLocation `` | `` FVector `` | out | — |
| `` CameraRotation `` | `` FRotator `` | out | — |

`` /Script/Blutility.PlacedEditorUtilityBase:GetLevelViewportCameraInfo ``

## `` PlacedEditorUtilityBase:GetSelectionSet ``

Возвращает текущий набор выбранных элементов в редакторе.  Обратите внимание, что для сборок без редактора вернётся пустой массив

Результат — `` TArray<AActor*> ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/Blutility.PlacedEditorUtilityBase:GetSelectionSet ``

## `` PlacedEditorUtilityBase:SelectNothing ``

Не выбирает ничего в редакторе (ещё один способ очистить выделенный элемент(-ы))

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Blutility.PlacedEditorUtilityBase:SelectNothing ``

## `` PlacedEditorUtilityBase:SetActorSelectionState ``

Задать состояние выборки для выбранного актора

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` bShouldBeSelected `` | `` bool `` | — | — |

`` /Script/Blutility.PlacedEditorUtilityBase:SetActorSelectionState ``

## `` PlacedEditorUtilityBase:SetLevelViewportCameraInfo ``

Задаёт информацию о положении камеры для основного окна просмотра редактора уровня.

@param        CameraLocation  Место, в которое будет перемещена камера.
@param        CameraRotation  Вращение, которое будет задано для камеры.

Результат — `` void ``.

Категория — Development|Editor.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CameraLocation `` | `` FVector `` | — | — |
| `` CameraRotation `` | `` FRotator `` | — | — |

`` /Script/Blutility.PlacedEditorUtilityBase:SetLevelViewportCameraInfo ``

