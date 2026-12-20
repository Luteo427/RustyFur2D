# ControlRigEditor

[Все модули](README.md)

## `` AIESelectionSets:AddSelectionToSetItem ``

Добавить область выделения к заданному набору

Результат — `` bool ``.

Категория — Set.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |

`` /Script/ControlRigEditor.AIESelectionSets:AddSelectionToSetItem ``

## `` AIESelectionSets:CreateMirror ``

Создать зеркальное отражение области выделения из существующего набора. Если набор не создан, возвращает пустой FGuid

Результат — `` FGuid ``.

Категория — Sets.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |

`` /Script/ControlRigEditor.AIESelectionSets:CreateMirror ``

## `` AIESelectionSets:CreateSetItemFromSelection ``

Создать выделенный набор из текущей области выделения. Если набор не создан, возвращает пустой FGuid

Результат — `` FGuid ``.

Категория — Sets.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

`` /Script/ControlRigEditor.AIESelectionSets:CreateSetItemFromSelection ``

## `` AIESelectionSets:DeleteAllSetItems ``

Удалить все наборы выделения

Результат — `` bool ``.

Категория — Set.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/ControlRigEditor.AIESelectionSets:DeleteAllSetItems ``

## `` AIESelectionSets:DeleteSetItem ``

Удалить выделенный набор

Результат — `` bool ``.

Категория — Set.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |

`` /Script/ControlRigEditor.AIESelectionSets:DeleteSetItem ``

## `` AIESelectionSets:ExportAsJsonFile ``

Экспортировать наборы в файл JSON

Результат — `` bool ``.

Категория — ImportExport.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` JsonFilePath `` | `` FFilePath `` | out, reference, const | — |

`` /Script/ControlRigEditor.AIESelectionSets:ExportAsJsonFile ``

## `` AIESelectionSets:ExportAsJsonString ``

Экспортировать наборы из строки

Результат — `` bool ``.

Категория — ImportExport.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutJsonString `` | `` FString `` | out | — |

`` /Script/ControlRigEditor.AIESelectionSets:ExportAsJsonString ``

## `` AIESelectionSets:GetActiveActors ``

Получить доступные для выделения акторы

Результат — `` TArray<AActor*> ``.

Категория — Actor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.AIESelectionSets:GetActiveActors ``

## `` AIESelectionSets:GetActiveSelectionSets ``

Получить текущий набор активных наборов для выделения с учётом активных акторов. При необходимости эта функция также выполнит такую настройку

Результат — `` TArray<FGuid> ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/ControlRigEditor.AIESelectionSets:GetActiveSelectionSets ``

## `` AIESelectionSets:GetAllActors ``

Получить все присутствующие акторы для выбора в выделенном наборе

Результат — `` TArray<AActor*> ``.

Категория — Actor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.AIESelectionSets:GetAllActors ``

## `` AIESelectionSets:GetItemColor ``

Получить цвет выделенного набора

Результат — `` bool ``.

Категория — Set.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |
| `` OutColor `` | `` FLinearColor `` | out | — |

`` /Script/ControlRigEditor.AIESelectionSets:GetItemColor ``

## `` AIESelectionSets:GetItemGuids ``

Получить ГУИД элементов набора, связанных с этим названием

Результат — `` void ``.

Категория — State.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ItemName `` | `` FText `` | out, reference, const | — |
| `` OutGuids `` | `` TArray<FGuid> `` | out | — |

`` /Script/ControlRigEditor.AIESelectionSets:GetItemGuids ``

## `` AIESelectionSets:GetItemName ``

Получить название выделенного набора

Результат — `` bool ``.

Категория — Set.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |
| `` OutName `` | `` FText `` | out | — |

`` /Script/ControlRigEditor.AIESelectionSets:GetItemName ``

## `` AIESelectionSets:GetItemRow ``

Получить строку набора для выделения

Результат — `` bool ``.

Категория — Set.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |
| `` OutRow `` | `` int32 `` | out | — |

`` /Script/ControlRigEditor.AIESelectionSets:GetItemRow ``

## `` AIESelectionSets:GetShowAndSetSelectedOnly ``

Необходимость отображать и настраивать только текущие области выделения

Результат — `` bool ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.AIESelectionSets:GetShowAndSetSelectedOnly ``

## `` AIESelectionSets:IsMultiAsset ``

Переименовать выделенный набор

Результат — `` bool ``.

Категория — Set.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |

`` /Script/ControlRigEditor.AIESelectionSets:IsMultiAsset ``

## `` AIESelectionSets:IsolateControls ``

Изолировать элементы управления только от этого выделенного набора для активных акторов

Результат — `` bool ``.

Категория — Visibility.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |

`` /Script/ControlRigEditor.AIESelectionSets:IsolateControls ``

## `` AIESelectionSets:KeyAll ``

Прописать выделенные наборы на активных акторах

Результат — `` bool ``.

Категория — Set.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |

`` /Script/ControlRigEditor.AIESelectionSets:KeyAll ``

## `` AIESelectionSets:LoadFromJsonFile ``

Загрузить наборы из файла JSON

Результат — `` bool ``.

Категория — ImportExport.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` JsonFilePath `` | `` FFilePath `` | out, reference, const | — |

`` /Script/ControlRigEditor.AIESelectionSets:LoadFromJsonFile ``

## `` AIESelectionSets:LoadFromJsonString ``

Загрузить наборы из строки

Результат — `` bool ``.

Категория — ImportExport.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` JsonString `` | `` FString `` | — | — |

`` /Script/ControlRigEditor.AIESelectionSets:LoadFromJsonString ``

## `` AIESelectionSets:RemoveSelectionFromSetItem ``

Удалить выбранное из указанного выделенного набора

Результат — `` bool ``.

Категория — Set.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |

`` /Script/ControlRigEditor.AIESelectionSets:RemoveSelectionFromSetItem ``

## `` AIESelectionSets:RenameSetItem ``

Переименовать выделенный набор

Результат — `` bool ``.

Категория — Set.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |
| `` NewName `` | `` FText `` | out, reference, const | — |

`` /Script/ControlRigEditor.AIESelectionSets:RenameSetItem ``

## `` AIESelectionSets:SelectItem ``

При выборе из выделенного набора выделяются все активные акторы

Результат — `` bool ``.

Категория — Set.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |
| `` bDoMirror `` | `` bool `` | — | — |
| `` bAdd `` | `` bool `` | — | — |
| `` bToggle `` | `` bool `` | — | — |
| `` bSelect `` | `` bool `` | — | `` true `` |

`` /Script/ControlRigEditor.AIESelectionSets:SelectItem ``

## `` AIESelectionSets:SetActorAsActive ``

Указать статус активности AActor, чтобы его можно или нельзя было выбирать из выделенного набора. Возвращает false, если не соответствует никаким наборам*.
      Если GetShowAndSetSelectedOnly() имеет значение true, состояние выделения актора имеет приоритет перед этим

Результат — `` bool ``.

Категория — Actor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InActor `` | `` AActor* `` | — | — |
| `` bSetActive `` | `` bool `` | — | — |

`` /Script/ControlRigEditor.AIESelectionSets:SetActorAsActive ``

## `` AIESelectionSets:SetItemColor ``

Установить цвет выделенного набора

Результат — `` bool ``.

Категория — Set.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |
| `` InColor `` | `` FLinearColor `` | out, reference, const | — |

`` /Script/ControlRigEditor.AIESelectionSets:SetItemColor ``

## `` AIESelectionSets:SetItemRow ``

Задать строку набора для выделения

Результат — `` bool ``.

Категория — Set.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |
| `` InRow `` | `` int32 `` | — | — |

`` /Script/ControlRigEditor.AIESelectionSets:SetItemRow ``

## `` AIESelectionSets:SetShowAndSetSelectedOnly ``

Указывает, отображать и настраивать только текущие области выделения или нет

Результат — `` void ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInShowSelectedOnly `` | `` bool `` | — | — |

`` /Script/ControlRigEditor.AIESelectionSets:SetShowAndSetSelectedOnly ``

## `` AIESelectionSets:ShowAllControls ``

Показать все элементы управления активных акторов из этого выделенного набора

Результат — `` bool ``.

Категория — Visibility.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |

`` /Script/ControlRigEditor.AIESelectionSets:ShowAllControls ``

## `` AIESelectionSets:ShowOrHideControls ``

Скрыть или показать элементы управления активных акторов из этого выделенного набора

Результат — `` bool ``.

Категория — Visibility.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGuid `` | `` FGuid `` | out, reference, const | — |
| `` bShow `` | `` bool `` | — | — |
| `` bDoMirror `` | `` bool `` | — | — |

`` /Script/ControlRigEditor.AIESelectionSets:ShowOrHideControls ``

## `` AnimLayer:AddSelectedInSequencer ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/ControlRigEditor.AnimLayer:AddSelectedInSequencer ``

## `` AnimLayer:GetActive ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.AnimLayer:GetActive ``

## `` AnimLayer:GetKeyed ``

В метаданных движка назначение этой функции не описано.

Результат — `` ECheckBoxState ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.AnimLayer:GetKeyed ``

## `` AnimLayer:GetLock ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.AnimLayer:GetLock ``

## `` AnimLayer:GetName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FText ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.AnimLayer:GetName ``

## `` AnimLayer:GetSelected ``

В метаданных движка назначение этой функции не описано.

Результат — `` ECheckBoxState ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.AnimLayer:GetSelected ``

## `` AnimLayer:GetType ``

В метаданных движка назначение этой функции не описано.

Результат — `` TEnumAsByte<EAnimLayerType> ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.AnimLayer:GetType ``

## `` AnimLayer:GetWeight ``

В метаданных движка назначение этой функции не описано.

Результат — `` double ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.AnimLayer:GetWeight ``

## `` AnimLayer:RemoveSelectedInSequencer ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/ControlRigEditor.AnimLayer:RemoveSelectedInSequencer ``

## `` AnimLayer:SelectWeightChannel ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bClearSelection `` | `` bool `` | — | — |

`` /Script/ControlRigEditor.AnimLayer:SelectWeightChannel ``

## `` AnimLayer:SetActive ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInActive `` | `` bool `` | — | — |

`` /Script/ControlRigEditor.AnimLayer:SetActive ``

## `` AnimLayer:SetKeyed ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/ControlRigEditor.AnimLayer:SetKeyed ``

## `` AnimLayer:SetLock ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInLock `` | `` bool `` | — | — |

`` /Script/ControlRigEditor.AnimLayer:SetLock ``

## `` AnimLayer:SetName ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — State.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FText `` | out, reference, const | — |

`` /Script/ControlRigEditor.AnimLayer:SetName ``

## `` AnimLayer:SetSelected ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInSelected `` | `` bool `` | — | — |
| `` bClearSelection `` | `` bool `` | — | — |

`` /Script/ControlRigEditor.AnimLayer:SetSelected ``

## `` AnimLayer:SetType ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayerType `` | `` TEnumAsByte<EAnimLayerType> `` | — | — |

`` /Script/ControlRigEditor.AnimLayer:SetType ``

## `` AnimLayer:SetWeight ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — State.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWeight `` | `` double `` | — | — |

`` /Script/ControlRigEditor.AnimLayer:SetWeight ``

## `` ControlRigAssetFactory:CreateControlRigFromSkeletalMeshOrSkeleton ``

Создать новый ресурс регулятора каркаса в пространстве контента проекта
на основе скелетной сетки или объекта скелета.
@param InSelectedObject SkeletalMesh / объект скелета, на основе которого создаётся ресурс Регулятора каркаса
@param bModularRig Если установлено значение true, то каркас будет создан как модульный

Результат — `` UControlRigRuntimeAsset* ``.

Категория — Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSelectedObject `` | `` UObject* `` | — | — |
| `` bModularRig `` | `` bool `` | const | `` false `` |

`` /Script/ControlRigEditor.ControlRigAssetFactory:CreateControlRigFromSkeletalMeshOrSkeleton ``

## `` ControlRigAssetFactory:CreateNewControlRigAsset ``

Создать новый ресурс регулятора каркаса в пространстве контента проекта.
@param InDesiredPackagePath Путь к пакету для ресурса регулятора каркаса
@param bModularRig Если установлено значение true, то каркас будет создан как модульный

Результат — `` UControlRigRuntimeAsset* ``.

Категория — Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDesiredPackagePath `` | `` FString `` | — | — |
| `` bModularRig `` | `` bool `` | const | `` false `` |

`` /Script/ControlRigEditor.ControlRigAssetFactory:CreateNewControlRigAsset ``

## `` ControlRigBlueprintEditorLibrary:CastToControlRigBlueprint ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Control Rig Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |
| `` Branches `` | `` ECastToControlRigBlueprintCases `` | out | — |
| `` AsControlRigBlueprint `` | `` UControlRigBlueprint* `` | out | — |

`` /Script/ControlRigEditor.ControlRigBlueprintEditorLibrary:CastToControlRigBlueprint ``

## `` ControlRigBlueprintEditorLibrary:CreateControlRigAssetFromBlueprint ``

В метаданных движка назначение этой функции не описано.

Результат — `` UControlRigRuntimeAsset* ``.

Категория — Control Rig Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRigBlueprint `` | `` UControlRigBlueprint* `` | — | — |

`` /Script/ControlRigEditor.ControlRigBlueprintEditorLibrary:CreateControlRigAssetFromBlueprint ``

## `` ControlRigBlueprintEditorLibrary:GetAvailableRigModules ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FRigModuleDescription> ``.

Категория — Control Rig Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/ControlRigEditor.ControlRigBlueprintEditorLibrary:GetAvailableRigModules ``

## `` ControlRigBlueprintEditorLibrary:GetAvailableRigUnits ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<UStruct*> ``.

Категория — Control Rig Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/ControlRigEditor.ControlRigBlueprintEditorLibrary:GetAvailableRigUnits ``

## `` ControlRigBlueprintEditorLibrary:GetCurrentlyOpenRigBlueprints ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<UControlRigBlueprint*> ``.

Категория — Control Rig Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/ControlRigEditor.ControlRigBlueprintEditorLibrary:GetCurrentlyOpenRigBlueprints ``

## `` ControlRigBlueprintEditorLibrary:GetHierarchy ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigHierarchy* ``.

Категория — Control Rig Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRigBlueprint `` | `` UControlRigBlueprint* `` | — | — |

`` /Script/ControlRigEditor.ControlRigBlueprintEditorLibrary:GetHierarchy ``

## `` ControlRigBlueprintEditorLibrary:GetHierarchyController ``

В метаданных движка назначение этой функции не описано.

Результат — `` URigHierarchyController* ``.

Категория — Control Rig Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRigBlueprint `` | `` UControlRigBlueprint* `` | — | — |

`` /Script/ControlRigEditor.ControlRigBlueprintEditorLibrary:GetHierarchyController ``

## `` ControlRigBlueprintEditorLibrary:GetPreviewMesh ``

В метаданных движка назначение этой функции не описано.

Результат — `` USkeletalMesh* ``.

Категория — Control Rig Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRigBlueprint `` | `` UControlRigBlueprint* `` | — | — |

`` /Script/ControlRigEditor.ControlRigBlueprintEditorLibrary:GetPreviewMesh ``

## `` ControlRigBlueprintEditorLibrary:RequestControlRigInit ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Control Rig Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRigBlueprint `` | `` UControlRigBlueprint* `` | — | — |

`` /Script/ControlRigEditor.ControlRigBlueprintEditorLibrary:RequestControlRigInit ``

## `` ControlRigBlueprintEditorLibrary:SetPreviewMesh ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Control Rig Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRigBlueprint `` | `` UControlRigBlueprint* `` | — | — |
| `` PreviewMesh `` | `` USkeletalMesh* `` | — | — |
| `` bMarkAsDirty `` | `` bool `` | — | `` true `` |

`` /Script/ControlRigEditor.ControlRigBlueprintEditorLibrary:SetPreviewMesh ``

## `` ControlRigBlueprintEditorLibrary:SetupAllEditorMenus ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Control Rig Blueprint.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/ControlRigEditor.ControlRigBlueprintEditorLibrary:SetupAllEditorMenus ``

## `` ControlRigBlueprintFactory:CreateControlRigFromSkeletalMeshOrSkeleton ``

Создать новый ресурс Регулятора каркаса в пространстве контента проекта
на основе скелетной сетки или объекта скелета.
@param InSelectedObject SkeletalMesh / объект скелета, на основе которого создаётся ресурс Регулятора каркаса
@param bModularRig Если true, то каркас будет создан как модульный

Результат — `` UControlRigBlueprint* ``.

Категория — Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSelectedObject `` | `` UObject* `` | — | — |
| `` bModularRig `` | `` bool `` | const | `` false `` |

`` /Script/ControlRigEditor.ControlRigBlueprintFactory:CreateControlRigFromSkeletalMeshOrSkeleton ``

## `` ControlRigBlueprintFactory:CreateNewControlRigAsset ``

Создать новый ресурс Регулятора каркаса в пространстве контента проекта.
@param InDesiredPackagePath Путь к пакету для ресурса Регулятора каркаса
@param bModularRig Если true, то каркас будет создан как модульный

Результат — `` UControlRigBlueprint* ``.

Категория — Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDesiredPackagePath `` | `` FString `` | — | — |
| `` bModularRig `` | `` bool `` | const | `` false `` |

`` /Script/ControlRigEditor.ControlRigBlueprintFactory:CreateNewControlRigAsset ``

## `` ControlRigContextMenuContext:GetControlRig ``

Получить активный экземпляр аниматора в окне просмотра

Результат — `` UControlRig* ``.

Категория — ControlRigEditorExtensions.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.ControlRigContextMenuContext:GetControlRig ``

## `` ControlRigContextMenuContext:GetControlRigAssetInterface ``

В метаданных движка назначение этой функции не описано.

Результат — `` TScriptInterface<IControlRigEditorAssetInterface> ``.

Категория — ControlRigEditorExtensions.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.ControlRigContextMenuContext:GetControlRigAssetInterface ``

## `` ControlRigContextMenuContext:GetControlRigBlueprint ``

Получить схему Регулятора каркаса, редактируемую в настоящий момент

Результат — `` UControlRigBlueprint* ``.

Категория — ControlRigEditorExtensions.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.ControlRigContextMenuContext:GetControlRigBlueprint ``

## `` ControlRigContextMenuContext:GetGraphNodeContextMenuContext ``

Возвращает контекст для контекстного меню узла графа

Результат — `` FControlRigGraphNodeContextMenuContext ``.

Категория — ControlRigEditorExtensions.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/ControlRigEditor.ControlRigContextMenuContext:GetGraphNodeContextMenuContext ``

## `` ControlRigContextMenuContext:GetRigHierarchyDragAndDropContext ``

Возвращает контекст для действия перетаскивания, в котором содержатся ключи исходного и целевого элементов

Результат — `` FControlRigRigHierarchyDragAndDropContext ``.

Категория — ControlRigEditorExtensions.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/ControlRigEditor.ControlRigContextMenuContext:GetRigHierarchyDragAndDropContext ``

## `` ControlRigContextMenuContext:GetRigHierarchyToGraphDragAndDropContext ``

Возвращает контекст для меню, которое появляется при перетаскивании из иерархии каркаса в граф каркаса

Результат — `` FControlRigRigHierarchyToGraphDragAndDropContext ``.

Категория — ControlRigEditorExtensions.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/ControlRigEditor.ControlRigContextMenuContext:GetRigHierarchyToGraphDragAndDropContext ``

## `` ControlRigContextMenuContext:IsAltDown ``

Возвращает true, если нажата любая клавиша Alt

Результат — `` bool ``.

Категория — ControlRigEditorExtensions.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.ControlRigContextMenuContext:IsAltDown ``

## `` ControlRigEditModeDelegateHelper:OnPoseInitialized ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public.

`` /Script/ControlRigEditor.ControlRigEditModeDelegateHelper:OnPoseInitialized ``

## `` ControlRigEditModeDelegateHelper:PostPoseUpdate ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Public.

`` /Script/ControlRigEditor.ControlRigEditModeDelegateHelper:PostPoseUpdate ``

## `` ControlRigEditModeInteractionEndedEvent__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InteractionKeys `` | `` FMultiControlRigElementSelection `` | — | — |

`` /Script/ControlRigEditor.ControlRigEditModeInteractionEndedEvent__DelegateSignature ``

## `` ControlRigEditModeInteractionStartedEvent__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InteractionKeys `` | `` FMultiControlRigElementSelection `` | — | — |
| `` InteractionType `` | `` EControlRigInteractionType `` | — | — |

`` /Script/ControlRigEditor.ControlRigEditModeInteractionStartedEvent__DelegateSignature ``

## `` ControlRigEditModeInteractionUpdatedEvent__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InteractionKeys `` | `` FMultiControlRigElementSelection `` | — | — |
| `` TransformContext `` | `` FControlRigInteractionTransformContext `` | — | — |

`` /Script/ControlRigEditor.ControlRigEditModeInteractionUpdatedEvent__DelegateSignature ``

## `` ControlRigSequencerEditorLibrary:AddAnimLayerFromSelection ``

Добавить слой анимации из объектов, выбранных в Sequencer
@return Возвращает индекс созданного слоя анимации

Результат — `` int32 ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig | Animation Layers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:AddAnimLayerFromSelection ``

## `` ControlRigSequencerEditorLibrary:AddAutoBake ``

Настроить рекордеры автоматического прописывания для связанных последовательностей анимации по заданным привязкам.
Аналог пункта контекстного меню "Добавить автоматическое прописывание" в интерфейсе Sequencer.
@param InBindings Привязки для настройки автоматического прописывания

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBindings `` | `` TArray<FMovieSceneBindingProxy> `` | out, reference, const | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:AddAutoBake ``

## `` ControlRigSequencerEditorLibrary:AddConstraint ``

Добавить ограничение, в том числе, возможно, к Sequencer, даже если оно открыто.
@param World Активный мир
@param InType Тип ограничения для создания
@param InChild Дескриптор для преобразуемого с ограничениями
@param InParent Дескриптор к родительскому элементу ограничения
@param bMaintainOffset Поддерживать смещение между дочерним и родительским элементами при установке ограничения
@return Возвращает ограничение, если оно создано полностью как \'nullptr\', если нет

Результат — `` UTickableConstraint* ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |
| `` InType `` | `` ETransformConstraintType `` | — | — |
| `` InChild `` | `` UTransformableHandle* `` | — | — |
| `` InParent `` | `` UTransformableHandle* `` | — | — |
| `` bMaintainOffset `` | `` bool `` | const | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:AddConstraint ``

## `` ControlRigSequencerEditorLibrary:AddMirroredControlsToSelection ``

Выбрать отражённые элементы управления в текущей выделенной области, сохранив текущее выделение

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:AddMirroredControlsToSelection ``

## `` ControlRigSequencerEditorLibrary:BakeConstraint ``

Прописать ограничение для опорных кадров с учётом переданных кадров. Для прописывания будет использоваться открытый Sequencer. См. ConstraintsScriptingLibrary для получения списка доступных ограничений.
@param World Активный мир.
@param Constraint Ограничение для прописывания. После прописывания функция будет определена как неактивная для диапазона прописываемых кадров
@param Frames Кадры для прописывания; если массив пуст, будут использоваться активные диапазоны времени ограничений для определения точки прописывания
@param TimeUnit Единица измерения времени для всех значений кадров и времени, как для частоты отображения, так и для разрешения такта
@return Возвращает true — в случае успеха, в противном случае — false

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |
| `` Constraint `` | `` UTickableConstraint* `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:BakeConstraint ``

## `` ControlRigSequencerEditorLibrary:BakeConstraints ``

Прописать ограничение для опорных кадров с учётом переданных настроек. Для прописывания будет использоваться открытый Sequencer. См. ConstraintsScriptingLibrary для получения списка доступных ограничений.
@param World Активный мир.
@param InConstraints Ограничения для прописывания.  После прописывания они будут определены как неактивные для диапазона прописываемых кадров
@param InSettings Настройки, используемые для прописывания
@return Возвращает true — в случае успеха, в противном случае — false

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |
| `` InConstraints `` | `` TArray<UTickableConstraint*> `` | out | — |
| `` InSettings `` | `` FBakingAnimationKeySettings `` | out, reference, const | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:BakeConstraints ``

## `` ControlRigSequencerEditorLibrary:BakeControlRigSpace ``

Прописывание указанных элементов управления Control Rig в указанное пространство на основе текущих настроек
@param InSequence Последовательность для прописывания
@param InControlRig ControlRig для прописывания
@param InControlNames Названия элементов управления для прописывания
@param InSettings  Настройки для прописывания, например, продолжительность прописывания, уменьшение количества опроных кадров и т. д.
@param TimeUnit Единица измерения для начального и конечного времени в параметре InSettings.

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` ULevelSequence* `` | — | — |
| `` InControlRig `` | `` UControlRig* `` | — | — |
| `` InControlNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` InSettings `` | `` FRigSpacePickerBakeSettings `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:BakeControlRigSpace ``

## `` ControlRigSequencerEditorLibrary:BakeTimeWarp ``

Прописать любое искажение времени из секции

@param InSection Секция, из которой прописывается искажение времени
@return true в случае успеха, false в противном случае

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSection `` | `` UMovieSceneControlRigParameterSection* `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:BakeTimeWarp ``

## `` ControlRigSequencerEditorLibrary:BakeToControlRig ``

Прописать текущую анимацию в привязке к дорожке регулятора каркаса
@param World Активный мир
@param LevelSequence Прописываемый LevelSequence
@param ControlRigClass Класс регулятора каркаса
@param ExportOptions Параметры экспорта для создания последовательности анимации
@param bKeyReduce Если true, выполняется сокращение опорных кадров на основе допустимой погрешности; если false, то нет
@param Tolerance Погрешность удаления опорных кадров, которые будут удалены при сокращении их количества; меньшая погрешность обычно означает удаление большего количества опорных кадров.
@param Binding Привязка, по которой выполняется прописывание
@param bResetControls Если true, все элементы управления будут возвращены к начальным значениям в каждом кадре
@return Возвращает true в случае успешного выполнения, в противном случае — false

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRigClass `` | `` UClass* `` | — | — |
| `` ExportOptions `` | `` UAnimSeqExportOption* `` | — | — |
| `` bReduceKeys `` | `` bool `` | — | — |
| `` Tolerance `` | `` float `` | — | — |
| `` Binding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` bResetControls `` | `` bool `` | — | `` true `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:BakeToControlRig ``

## `` ControlRigSequencerEditorLibrary:BatchGetControlTransforms ``

Получить по одному массиву для каждого кадра указанных значений регулятора каркаса для указанных названий элементов управления.
@param LevelSequence Активная последовательность для получения значений, если не задано, будет использоваться последовательность уровня, открытая в Sequencer
@param ControlRig Регулятор каркаса
@param ControlNames Названия элементов управления
@param Frames Время получения значений
@param Space Пространство (локальное или глобальное), в котором будут находиться преобразования
@param TimeUnit Единица измерения значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает массив для каждого элемента управления, содержащий преобразования для каждого кадра. Примечание: длина этого массива может не быть равна длине массива названий элементов управления
при наличии недопустимых ControlNames

Результат — `` TArray<FArrayOfRigControlTransforms> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` Space `` | `` EControlRigTransformSpace `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:BatchGetControlTransforms ``

## `` ControlRigSequencerEditorLibrary:BatchSetControlTransforms ``

Установить из преобразований управления для разных элементов управления в указанном пространстве в разных кадрах
@param LevelSequence Активная последовательность для получения значений, если не задано, будет использоваться последовательность уровня, открытая в Sequencer
@param ControlRig Регулятор каркаса
@param Controls Набор элементов управления с их преобразованиями, CachedElements может быть установлен на этом, если не задано
@param Frames Время для получения значений
@param Space Пространство (локальное или глобальное), в котором будут находиться преобразования
@param OptionalSectionToSet Секция, которая должна получить опорные кадры, если не задано, будет использоваться текущая секция для настройки опорных кадров на дорожке.
@param TimeUnit Единица измерения для значений кадра в частоте отображения или разрешении такта
@return Возвращает true в случае успеха, в противном случае — false

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` Controls `` | `` TArray<FArrayOfRigControlTransforms> `` | out, reference, const | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` Space `` | `` EControlRigTransformSpace `` | — | — |
| `` OptionalSectionToSet `` | `` UMovieSceneControlRigParameterSection* `` | — | `` None `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:BatchSetControlTransforms ``

## `` ControlRigSequencerEditorLibrary:BlendValuesOnSelected ``

Выполнить указанную операцию смешивания на основе выбранных опорных кадров в редакторе кривых или выбранных элементов управления аниматора
@param LevelSequence Функция LevelSequence, загружаемая в редактор
@param EAnimToolBlendOperation Операция для выполнения
@param BlendValue Используемое значение смешивания, диапазон от -1 (смешивание с предыдущим) до 1 (смешивание со следующим)

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` BlendOperation `` | `` EAnimToolBlendOperation `` | — | — |
| `` BlendValue `` | `` float `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:BlendValuesOnSelected ``

## `` ControlRigSequencerEditorLibrary:ClearSelection ``

Очистить выделение

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:ClearSelection ``

## `` ControlRigSequencerEditorLibrary:ClosePoseLibraryTab ``

Закрывает панель библиотеки поз Регулятора каркаса.

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:ClosePoseLibraryTab ``

## `` ControlRigSequencerEditorLibrary:CollapseControlRigAnimLayers ``

Свернуть и прописать все секции и слои на дорожке регулятора каркаса в одну секцию.

@param InSequence Последовательность, у которой есть дорожка для сворачивания
@param InTrack Дорожка слоёв для сворачивания
@param bKeyReduce Если true, выполняется уменьшение опорных кадров на основе допуска; если false, то нет
@param Допуск, по которому опорные кадры будут удалены при их уменьшении; меньший допуск обычно означает удаление большего числа опорных кадров.

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` ULevelSequence* `` | — | — |
| `` InTrack `` | `` UMovieSceneControlRigParameterTrack* `` | — | — |
| `` bKeyReduce `` | `` bool `` | — | `` false `` |
| `` Tolerance `` | `` float `` | — | `` 0.001000 `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:CollapseControlRigAnimLayers ``

## `` ControlRigSequencerEditorLibrary:CollapseControlRigAnimLayersWithSettings ``

Свернуть и прописать все секции и слои на регуляторе каркаса в одну секцию, используя переданные настройки.

@param InSequence Последовательность, у которой есть дорожка для сворачивания
@param InTrack Дорожка слоёв для сворачивания
@param InSettings Настройки, которые определяют способ сворачивания

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` ULevelSequence* `` | — | — |
| `` InTrack `` | `` UMovieSceneControlRigParameterTrack* `` | — | — |
| `` InSettings `` | `` FBakingAnimationKeySettings `` | out, reference, const | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:CollapseControlRigAnimLayersWithSettings ``

## `` ControlRigSequencerEditorLibrary:Compensate ``

Компенсировать ограничение в указанное время
@param InConstraint Ограничение для компенсации
@param InTime Время для компенсации
@param TimeUnit Единица измерения InTime для частоты отображения или разрешения такта
@return Возвращает true, если может выполнить компенсацию

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InConstraint `` | `` UTickableConstraint* `` | — | — |
| `` InTime `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:Compensate ``

## `` ControlRigSequencerEditorLibrary:CompensateAll ``

Компенсировать ограничение на всех опорных кадрах
@param InConstraint Ограничение для компенсации
@return Возвращает true, если может выполнить компенсацию

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InConstraint `` | `` UTickableConstraint* `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:CompensateAll ``

## `` ControlRigSequencerEditorLibrary:ControlRigCopyVectorParameterCurvesToTransform ``

Копировать кривые с внутренними параметрами из кривых векторного регулятора каркаса для преобразования кривых; это необходимо, если тип вектора изменится на тип преобразования
Вам потребуется сначала запустить этот сценарий, пересохранить его, и тогда при последующей загрузке кривые должны будут отображаться корректно в элементе управления преобразованием
@param InTrack Дорожка регулятора каркаса для преобразования
@param InControlName Название существующего элемента управления векторного типа
@param InType Тип конвертируемого элемента управления, ERigControlType::Position,Rotator, либо масштаб
@param Возвращает true, если будет сконвертирована хотя бы одна секция, и false, если ничего не будет сконвертировано

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTrack `` | `` UMovieSceneControlRigParameterTrack* `` | — | — |
| `` InControlName `` | `` FName `` | out, reference, const | — |
| `` InType `` | `` ERigControlType `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:ControlRigCopyVectorParameterCurvesToTransform ``

## `` ControlRigSequencerEditorLibrary:DeleteAnimLayer ``

Удалить слой анимации при указанном индексе
@param Index Индекс, при котором существует слой анимации
@return Возвращает значение true при успешной операции, в противном случае — false

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig | Animation Layers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:DeleteAnimLayer ``

## `` ControlRigSequencerEditorLibrary:DeleteConstraintKey ``

Удалить опорный кадр для ограничения в указанное время.
@param InConstraint Ограничение, опорный кадр которого подлежит перемещению
@param ConstraintSection Секция, содержащая опорный кадр ограничения
@param InTime Время для удаления ограничения.
@param TimeUnit Единица измерения InTime для частоты отображения или разрешения такта
@return Возвращает false, в случае ошибки функции. Например, ошибка возникает при отсутствии в этот момент опорного кадра.

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Constraint `` | `` UTickableConstraint* `` | — | — |
| `` ConstraintSection `` | `` UMovieSceneSection* `` | — | — |
| `` InTime `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:DeleteConstraintKey ``

## `` ControlRigSequencerEditorLibrary:DeleteControlRigSpace ``

Удалить опорный кадр Регулятора каркаса для элемента управления в указанное время. При этом будут удалены все прикреплённые опорные кадры Регулятора каркаса для этого момента времени и будет выполнена необходимая компенсация для нового пространства.

@param InSequence Последовательность для установки пространства
@param InControlRig Регулятор каркаса с элементом управления
@param InControlName Название элемента управления
@param InTime Время для удаления пространства.
@param TimeUnit Единица измерения InTime для частоты отображения или разрешения такта
@return Возвращает false в случае ошибки функции. Например, ошибка возникает при отсутствии в этот момент опорного кадра.

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` ULevelSequence* `` | — | — |
| `` InControlRig `` | `` UControlRig* `` | — | — |
| `` InControlName `` | `` FName `` | — | — |
| `` InTime `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:DeleteControlRigSpace ``

## `` ControlRigSequencerEditorLibrary:DeleteLinkedAnimSequence ``

Удалить двустороннюю связь между AnimSequence, принадлежащей указанной привязке, и её LevelSequence.
@param Binding Привязка, чью связанную AnimSequence нужно отвязать
@return Возвращает true, если связанная AnimSequence была найдена и отвязана.

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Binding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:DeleteLinkedAnimSequence ``

## `` ControlRigSequencerEditorLibrary:DeleteLinkedAnimTrack ``

Удаляет привязанный анимационный трек и его связанную последовательность анимации для указанной привязки.
@param Binding Привязка, у которой нужно удалить связанный трек и анимационную последовательность
@return Возвращает true, если связанный трек был найден и удалён.

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Binding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:DeleteLinkedAnimTrack ``

## `` ControlRigSequencerEditorLibrary:DeleteTimeWarp ``

Удалить любой timewarp из секции

@param InSection Секция, из которой нужно удалить timewarp
@return Возвращает true, если операция успешно выполнена; в противном случае — false

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSection `` | `` UMovieSceneControlRigParameterSection* `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:DeleteTimeWarp ``

## `` ControlRigSequencerEditorLibrary:DuplicateAnimLayer ``

Дублировать слой анимации при указанном индексе
@param Index Индекс, при котором существует слой анимации
@return Возвращает индекс нового слоя, а если ничего не создаётся — значение –1

Результат — `` int32 ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig | Animation Layers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:DuplicateAnimLayer ``

## `` ControlRigSequencerEditorLibrary:ExportAnimSequenceFromSequencer ``

Экспорт, переданный в привязке как последовательность анимации, с использованием открытого видеоряда в Sequencer. Используйте эту функцию вместо
USequencerToolsFunctionLibrary::ExportAnimSequence, когда экспортируется последовательность анимации из временного актора, который не может быть создан динамически
в закрытой системе.

@AnimSequence Последовательность AnimSequence, в которую выполняется сохранение.
@ExportOption Параметры экспорта для последовательности.
@InBinding Привязка к экспорту, в которой есть компонент skelmesh
@InAnimSequenceFilename Создаваемый файл
@bCreateLink  Если true, будет создана связь между последовательностью анимации и видеорядом

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimSequence `` | `` UAnimSequence* `` | — | — |
| `` ExportOption `` | `` UAnimSeqExportOption* `` | — | — |
| `` Binding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` bCreateLink `` | `` bool `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:ExportAnimSequenceFromSequencer ``

## `` ControlRigSequencerEditorLibrary:ExportFBXFromControlRigSection ``

Экспортирует FBX из указанной секции регулятора каркаса.

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | FBX.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` ULevelSequence* `` | — | — |
| `` Section `` | `` UMovieSceneControlRigParameterSection* `` | const | — |
| `` ExportFBXControlRigSettings `` | `` UMovieSceneUserExportFBXControlRigSettings* `` | const | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:ExportFBXFromControlRigSection ``

## `` ControlRigSequencerEditorLibrary:FindOrCreateControlRigComponentTrack ``

Найти или создать компонент регулятора каркаса.
@param World Мир для временного создания компонента, если привязка является создаваемой
@param LevelSequence Последовательность LevelSequence для поиска или создания
@param InBinding Привязка актора или компонента для поиска или создания дорожек регуляторов каркаса
@return Возвращает массив найденных или созданных регуляторов каракаса компонента

Результат — `` TArray<UMovieSceneTrack*> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:FindOrCreateControlRigComponentTrack ``

## `` ControlRigSequencerEditorLibrary:FindOrCreateControlRigTrack ``

Найти или создать дорожку регулятора каркаса для конкретного класса на основе привязки
@param World Мир для временного создания компонента, если привязка выполняется для временного актора
@param LevelSequence Последовательность LevelSequence для поиска или создания
@param ControlRigClass Класс регулятора каркаса
@param InBinding Привязка актора или компонента для поиска или создания дорожки регулятора каркаса
@return Вернуть найденную или созданную дорожку

Результат — `` UMovieSceneTrack* ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRigClass `` | `` UClass* `` | const | — |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` bIsLayeredControlRig `` | `` bool `` | — | `` false `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:FindOrCreateControlRigTrack ``

## `` ControlRigSequencerEditorLibrary:FrameSelection ``

Рамка текущего выбора элементов управления

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:FrameSelection ``

## `` ControlRigSequencerEditorLibrary:GetActorWorldTransform ``

Получить преобразование мира акторов в указанное время
@param LevelSequence Активная последовательность, для которой проводится преобразование
@param Actor Актор
@param Frame Время получения преобразования
@param TimeUnit Единица измерения значений кадра, т. е. частоты отображения или тактового разрешения
@return Возвращает преобразование мира

Результат — `` FTransform ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetActorWorldTransform ``

## `` ControlRigSequencerEditorLibrary:GetActorWorldTransforms ``

Получить преобразования мира акторов в указанное время
@param LevelSequence Активная последовательность, для которой проводится преобразование
@param Actor Актор
@param Frames Значения времени получения преобразования
@param TimeUnit Единица измерения значений кадра, т. е. частоты отображения или тактового разрешения
@return Возвращает преобразования мира

Результат — `` TArray<FTransform> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetActorWorldTransforms ``

## `` ControlRigSequencerEditorLibrary:GetAnimLayerIndex ``

Вспомогательная функция для получения индекса в массиве слоёв анимации из слоя анимации
@param Anim Слой, для которого нужно получить индекс
@return Возвращает индекс для слоя анимации или INDEX_NONE(-1), если он не существует

Результат — `` int32 ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig | Animation Layers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimLayer `` | `` UAnimLayer* `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetAnimLayerIndex ``

## `` ControlRigSequencerEditorLibrary:GetAnimLayers ``

Получить объекты слоёв с анимацией, создаст, если для bAddIfDoesNotExist установлено значение true
@param bAddIfDoesNotExist Если не существует, необходимо создать
@return Возвращает массив объектов слоёв с анимацией, если они существуют в активном Sequencer

Результат — `` TArray<UAnimLayer*> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig | Animation Layers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bAddIfDoesNotExist `` | `` bool `` | — | `` true `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetAnimLayers ``

## `` ControlRigSequencerEditorLibrary:GetConstraintKeys ``

Получить опорные кадры ограничения для указанного ограничения
@param InConstraint Ограничение для получения
@param ConstraintSection Секция с опорным кадром ограничения
@param OutBools Массив, которые является активным или неактивным в указанное время
@param OutFrames Сроки для опорных кадров
@param TimeUnit Единица параметров времени, в виде частоты отображения или тактового разрешения
@return Возвращает значение true, если получены опорные кадры от этого ограничения

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InConstraint `` | `` UTickableConstraint* `` | — | — |
| `` ConstraintSection `` | `` UMovieSceneSection* `` | — | — |
| `` OutBools `` | `` TArray<bool> `` | out | — |
| `` OutFrames `` | `` TArray<FFrameNumber> `` | out | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetConstraintKeys ``

## `` ControlRigSequencerEditorLibrary:GetConstraintsForHandle ``

Получить все ограничения для этого объекта, который описывается как преобразуемый дескриптор
@param InChild Дескриптор для поиска контролирующих его ограничений
@return Возвращает массив ограничений, которым ограничивается этот дескриптор.

Результат — `` TArray<UTickableConstraint*> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorld `` | `` UWorld* `` | — | — |
| `` InChild `` | `` UTransformableHandle* `` | const | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetConstraintsForHandle ``

## `` ControlRigSequencerEditorLibrary:GetControlRigPriorityOrder ``

Получить порядок приоритетов Регулятора каркаса

Результат — `` int32 ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTrack `` | `` UMovieSceneTrack* `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetControlRigPriorityOrder ``

## `` ControlRigSequencerEditorLibrary:GetControlRigWorldTransform ``

Получить преобразование мира элемента управления ControlRig в указанное время
@param LevelSequence Активная последовательность, для которой проводится трансформация
@param ControlRig ControlRig
@param ControlName Имя элемента управления
@param Frame Время преобразования
@param TimeUnit Единица измерения значений кадра, т. е. частоты отображения или тактового разрешения
@return Возвращает преобразование мира

Результат — `` FTransform ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetControlRigWorldTransform ``

## `` ControlRigSequencerEditorLibrary:GetControlRigWorldTransforms ``

Получить трансформацию мира элемента управления ControlRig в указанные моменты времени
@param LevelSequence Активная последовательность, для которой проводится трансформация
@param ControlRig ControlRig
@param ControlName Имя элемента управления
@param Frames Значения времени преобразования
@param TimeUnit единица измерения значений кадра, т. е. частоты отображения или тактового разрешения
@return Возвращает преобразование мира

Результат — `` TArray<FTransform> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetControlRigWorldTransforms ``

## `` ControlRigSequencerEditorLibrary:GetControlRigs ``

Получить все Регуляторы каркаса и их связи в видеоряде
@param LevelSequence Последовательность сцен видеоролика, для поиска Регулятора каркаса
@return Возвращает список Регуляторов каркаса в видеоряде.

Результат — `` TArray<FControlRigSequencerBindingProxy> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetControlRigs ``

## `` ControlRigSequencerEditorLibrary:GetControlValues ``

Получить по одному массиву для каждого кадра указанных значений регулятора каркаса для указанных названий элементов управления. Использовать функции URigHierarchy::Get*FromControlValue для конвертации этих значений
FRigControlValue в значения Bool,Rotator,EulerTransform и т. д.
@param LevelSequence Активная последовательность, для которой необходимо получать значения; если её не задать, будет использоваться видеоряд, открытый в Sequencer
@param ControlRig ControlRig
@param ControlNames Названия элементов управления
@param Frames Время для получения значений
@param TimeUnit Единица значений кадра, в частоте отображения, либо в разрешении тактов
@return Возвращает массив для каждого элемента управления, содержащего значения элемента управления для каждого кадра. Примечание: длина этого массива может не быть равна длине массива названий элементов управления
при наличии недопустимых ControlNames

Результат — `` TArray<FArrayOfRigControlValues> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetControlValues ``

## `` ControlRigSequencerEditorLibrary:GetControlsMask ``

Получить маску элементов управления для заданного ControlName

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSection `` | `` UMovieSceneSection* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetControlsMask ``

## `` ControlRigSequencerEditorLibrary:GetDefaultParentKey ``

Получить родительский опорный кадр по умолчанию; может использоваться в родительском пространстве.

Результат — `` FRigElementKey ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetDefaultParentKey ``

## `` ControlRigSequencerEditorLibrary:GetFKControlRigApplyMode ``

Получить узел применения каркаса ПК.
@param InControlRig тестируемый каркас
@return Возвращает режим EControlRigFKRigExecuteMode, в котором находится каркас (замена, добавление или прямое воздействие)

Результат — `` EControlRigFKRigExecuteMode ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControlRig `` | `` UControlRig* `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetFKControlRigApplyMode ``

## `` ControlRigSequencerEditorLibrary:GetLinkedAnimTrack ``

Получить связанную дорожку анимации для заданной привязки (поиск только для чтения).
@param InBinding Привязка для поиска
@return Связанная дорожка UMovieSceneTrack или nullptr, если таковой не существует

Результат — `` UMovieSceneTrack* ``.

Категория — Editor Scripting | Sequencer Tools | Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLinkedAnimTrack ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigBool ``

Получить логическое значение для управления ControlRig в конкретный момент времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого логического элемента управления
@param Frame Момент времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значение в указанный момент времени

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigBool ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigBools ``

Получить логические значения для управления ControlRig в конкретные моменты времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого логического элемента управления
@param Frames Моменты времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значения в указанные моменты времени

Результат — `` TArray<bool> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigBools ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigEulerTransform ``

Получить значение EulerTransform для управления ControlRig в конкретный момент времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого элемента управления типа EulerTransform
@param Frame Момент времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значение в указанный момент времени

Результат — `` FEulerTransform ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigEulerTransform ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigEulerTransforms ``

Получить значения EulerTransform для управления ControlRig в конкретные моменты времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого элемента управления типа EulerTransform
@param Frames Моменты времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значения в указанные моменты времени

Результат — `` TArray<FEulerTransform> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigEulerTransforms ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigFloat ``

Получить значение с плавающей запятой для управления ControlRig в конкретный момент времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого элемента управления с плавающей запятой
@param Frame Момент времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значение в указанный момент времени

Результат — `` float ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigFloat ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigFloats ``

Получить значения с плавающей запятой для управления ControlRig в конкретные моменты времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого элемента управления с плавающей запятой
@param Frames Моменты времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значения в указанные моменты времени

Результат — `` TArray<float> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigFloats ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigInt ``

Получить целочисленное значение для управления ControlRig в конкретный момент времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название элемента управления с целочисленным значением
@param Frame Момент времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значение в указанный момент времени

Результат — `` int32 ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigInt ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigInts ``

Получить целочисленные значения для управления ControlRig в конкретные моменты времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого элемента управления с целочисленным значением
@param Frames Моменты времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значения в указанные моменты времени

Результат — `` TArray<int32> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigInts ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigPosition ``

Получить значение Position для управления ControlRig в конкретный момент времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого элемента управления типа Position
@param Frame Момент времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значение в указанный момент времени

Результат — `` FVector ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigPosition ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigPositions ``

Получить значения Position для управления ControlRig в конкретные моменты времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого элемента управления типа Position
@param Frames Моменты времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значения в указанные моменты времени

Результат — `` TArray<FVector> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigPositions ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigRotator ``

Получить значение Rotator для управления ControlRig в конкретный момент времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого элемента управления типа Rotator
@param Frame Момент времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значение в указанный момент времени

Результат — `` FRotator ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigRotator ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigRotators ``

Получить значения Rotator для управления ControlRig в конкретные моменты времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого элемента управления типа Rotator
@param Frames Моменты времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значения в указанные моменты времени

Результат — `` TArray<FRotator> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigRotators ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigScale ``

Получить значение Scale для управления ControlRig в конкретный момент времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого элемента управления типа Scale
@param Frame Момент времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значение в указанный момент времени

Результат — `` FVector ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigScale ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigScales ``

Получить значения Scale для управления ControlRig в конкретные моменты времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого элемента управления типа Scale
@param Frames Моменты времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значения в указанные моменты времени

Результат — `` TArray<FVector> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigScales ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigTransform ``

Получить значение Transform для управления ControlRig в конкретный момент времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого элемента управления типа Transform
@param Frame Момент времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значение в указанный момент времени

Результат — `` FTransform ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigTransform ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigTransformNoScale ``

Получить значение TransformNoScale для управления ControlRig в конкретный момент времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого элемента управления типа TransformNoScale
@param Frame Момент времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значение в указанный момент времени

Результат — `` FTransformNoScale ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigTransformNoScale ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigTransformNoScales ``

Получить значения TransformNoScale для управления ControlRig в конкретные моменты времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого элемента управления типа TransformNoScale
@param Frames Моменты времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значения в указанные моменты времени

Результат — `` TArray<FTransformNoScale> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigTransformNoScales ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigTransforms ``

Получить значения Transform для управления ControlRig в конкретные моменты времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого элемента управления типа Transform
@param Frames Моменты времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значения в указанные моменты времени

Результат — `` TArray<FTransform> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigTransforms ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigVector2D ``

Получить значение Vector2D для управления ControlRig в конкретный момент времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого элемента управления типа Vector2D
@param Frame Момент времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значение в указанный момент времени

Результат — `` FVector2D ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigVector2D ``

## `` ControlRigSequencerEditorLibrary:GetLocalControlRigVector2Ds ``

Получить значения Vector2D для управления ControlRig в конкретные моменты времени
@param LevelSequence Активная последовательность, для которой нужно получить значение
@param ControlRig ControlRig
@param ControlName Название получаемого элемента управления типа Vector2D
@param Frames Моменты времени для получения значения
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@return Возвращает значения в указанные моменты времени

Результат — `` TArray<FVector2D> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetLocalControlRigVector2Ds ``

## `` ControlRigSequencerEditorLibrary:GetOrCreateLinkedAnimTrack ``

Найти или создать связанную дорожку анимации для заданной привязки. То же, что и настройка AutoBake в интерфейсе.
Создаёт необходимую структуру дорожки, связанную последовательность анимации и секцию, если их нет.
@param InBinding Привязка для поиска или создания связанной дорожки
@return Связанная дорожка UMovieSceneTrack или nullptr в случае неудачи

Результат — `` UMovieSceneTrack* ``.

Категория — Editor Scripting | Sequencer Tools | Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetOrCreateLinkedAnimTrack ``

## `` ControlRigSequencerEditorLibrary:GetSelectionSets ``

Получить объекты из наборов для выделения, создаст, создаст, если для bAddIfDoesNotExist установлено значение true
@param bAddIfDoesNotExist Если не существует, необходимо создать
@return Возвращает объект основного набора для выделения, содержащий операции, которые вы можете выполнить для создания и использования наборов для выделения

Результат — `` UAIESelectionSets* ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig | Selection Sets.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bAddIfDoesNotExist `` | `` bool `` | — | `` true `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetSelectionSets ``

## `` ControlRigSequencerEditorLibrary:GetSkeletalMeshComponentWorldTransform ``

Получить преобразование мира SkeletalMeshComponent в указанное время
@param LevelSequence Активная последовательность, для которой проводится преобразование
@param SkeletalMeshComponent Компонент SkeletalMeshComponent
@param Frame Время получения преобразования
@param TimeUnit Единица измерения значений кадра, т. е. частоты отображения или тактового разрешения
@param ReferenceName Необязательное название средства присвоения ссылок.
@return Возвращает преобразование мира

Результат — `` FTransform ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` ReferenceName `` | `` FName `` | — | `` None `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetSkeletalMeshComponentWorldTransform ``

## `` ControlRigSequencerEditorLibrary:GetSkeletalMeshComponentWorldTransforms ``

Получить преобразования мира SkeletalMeshComponents для указанных значений времени
@param LevelSequence Активная последовательность, для которой проводится преобразование
@param SkeletalMeshComponent Компонент SkeletalMeshComponent
@param Frames Значения времени получения преобразования
@param TimeUnit Единица измерения значений кадра, т. е. частоты отображения или тактового разрешения
@param ReferenceName Необязательное название средства присвоения ссылок
@return Возвращает преобразования мира

Результат — `` TArray<FTransform> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` ReferenceName `` | `` FName `` | — | `` None `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetSkeletalMeshComponentWorldTransforms ``

## `` ControlRigSequencerEditorLibrary:GetSpaceChannel ``

Получить канал пространства по указанным регулятору каркаса и названию элемента управления. При необходимости создаст его. Примечание: пространства всегда будут находиться на первой секции.

@param InSequence Последовательность, по которой следует получить канал пространства
@param InControlRig ControlRig с элементом управления
@param InControlName Название элемента управления, по которому должен присутствовать канал пространства
@param bCreateIfNeeded Создать канал, если он не существует
@return возвращает канал пространства, если он существует или был создан на основе bCreateIfNeeded

Результат — `` UMovieSceneScriptingChannel* ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` UMovieSceneSequence* `` | — | — |
| `` InControlRig `` | `` UControlRig* `` | — | — |
| `` InControlName `` | `` FName `` | — | — |
| `` bCreateIfNeeded `` | `` bool `` | — | `` true `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetSpaceChannel ``

## `` ControlRigSequencerEditorLibrary:GetVisibleControlRigs ``

Получить все видимые Регуляторы каркаса на уровне
@return Возвращает список видимых Регуляторов каркаса

Результат — `` TArray<UControlRig*> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetVisibleControlRigs ``

## `` ControlRigSequencerEditorLibrary:GetWorldSpaceReferenceKey ``

Получить опорный кадр пространства мира по умолчанию; может использоваться в пространстве мира.

Результат — `` FRigElementKey ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:GetWorldSpaceReferenceKey ``

## `` ControlRigSequencerEditorLibrary:HideAllControls ``

Прячет все элементы управления для выбранного фрагмента

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSection `` | `` UMovieSceneSection* `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:HideAllControls ``

## `` ControlRigSequencerEditorLibrary:ImportFBXToControlRigTrack ``

Импорт FBX в регулятор каркаса с указанной дорожкой и секцией
*
* @param InWorld Мир, в который выполняется импорт
@param InSequence Последовательность для импорта
@param InTrack Дорожка, в которую выполняется импорт
@param InSection Секция, в которую выполняется импорт, может быть нулевой, и в этом случае используется секция дорожки для опорной точки
@param SelectedControlRigNames Список выбранных названий регуляторов каркаса. Используются, если ImportFBXControlRigSettings->bImportOntoSelectedControls равняется — true
@param ImportFBXControlRigSettings Настройки для управления импортом.
@param InImportFileName Путь к файлу FBX для создания

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | FBX.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` World `` | `` UWorld* `` | — | — |
| `` InSequence `` | `` ULevelSequence* `` | — | — |
| `` InTrack `` | `` UMovieSceneControlRigParameterTrack* `` | — | — |
| `` InSection `` | `` UMovieSceneControlRigParameterSection* `` | — | — |
| `` SelectedControlRigNames `` | `` TArray<FString> `` | out, reference, const | — |
| `` ImportFBXControlRigSettings `` | `` UMovieSceneUserImportFBXControlRigSettings* `` | — | — |
| `` ImportFilename `` | `` FString `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:ImportFBXToControlRigTrack ``

## `` ControlRigSequencerEditorLibrary:InvertInputPose ``

Инвертировать вводимую позу — установит многоуровневые регуляторы каркаса в позу по умолчанию, для типов без многослойности — то же самое, что и ZeroTransforms.
      @param bSelectionOnly Только для регуляторов каркаса с выбранными элементами управления
      @param bIncludeChannels Включить каналы в дополнение к родительскому контролю

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSelectionOnly `` | `` bool `` | — | — |
| `` bIncludeChannels `` | `` bool `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:InvertInputPose ``

## `` ControlRigSequencerEditorLibrary:IsFKControlRig ``

Оснащён ли Регулятор каркаса прямой кинематикой.
@param InControlRig Каркас для проверки наличия прямой кинематики в Регуляторе каркаса

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControlRig `` | `` UControlRig* `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:IsFKControlRig ``

## `` ControlRigSequencerEditorLibrary:IsLayeredControlRig ``

Регулятор каркаса является многоуровневым.
@param InControlRig Регулятор каркаса для проверки на многоуровневость

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControlRig `` | `` UControlRig* `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:IsLayeredControlRig ``

## `` ControlRigSequencerEditorLibrary:IsolateLinkedAnimTrack ``

Изолировать или отменить изоляцию связанной дорожки анимации для указанной привязки.
При изоляции: включает связанную дорожку анимации и отключает другие дорожки анимации / регулятора каркаса.
При отмене изоляции восстанавливается предыдущее состояние вычисления.
@param InBinding Привязка, связанную дорожку которой нужно изолировать
@param bIsolate True — изолировать, false — отменить изоляцию
@return True, если было изменено состояние вычисления хотя бы одной дорожки

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` bIsolate `` | `` bool `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:IsolateLinkedAnimTrack ``

## `` ControlRigSequencerEditorLibrary:IsolateLinkedAnimTracksForAllBindings ``

Изолировать или отменить изоляцию связанных дорожек анимации для каждой привязки в сфокусированном видеоролике Sequencer.
@param bIsolate True — изолировать, false — отменить изоляцию
@return Возвращает true, если было изменено состояние вычисления хотя бы одной дорожки

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsolate `` | `` bool `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:IsolateLinkedAnimTracksForAllBindings ``

## `` ControlRigSequencerEditorLibrary:KeyControls ``

Элементы управления во фрагменте на текущем кадре

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSection `` | `` UMovieSceneSection* `` | — | — |
| `` ControlNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:KeyControls ``

## `` ControlRigSequencerEditorLibrary:KeyControlsAtFrames ``

Элементы управления во фрагменте на указанном кадре

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSection `` | `` UMovieSceneSection* `` | — | — |
| `` ControlNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` AtTimes `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:KeyControlsAtFrames ``

## `` ControlRigSequencerEditorLibrary:LoadAnimSequenceIntoControlRigSection ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MovieSceneSection `` | `` UMovieSceneSection* `` | — | — |
| `` AnimSequence `` | `` UAnimSequence* `` | — | — |
| `` SkelMeshComp `` | `` USkeletalMeshComponent* `` | — | — |
| `` InStartFrame `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` bKeyReduce `` | `` bool `` | — | `` false `` |
| `` Tolerance `` | `` float `` | — | `` 0.001000 `` |
| `` Interpolation `` | `` EMovieSceneKeyInterpolation `` | — | `` SmartAuto `` |
| `` bResetControls `` | `` bool `` | — | `` true `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:LoadAnimSequenceIntoControlRigSection ``

## `` ControlRigSequencerEditorLibrary:LoadAnimSequenceIntoControlRigSectionWithRange ``

Загрузить последовательность анимации в данный регулятор каркаса
@param MovieSceneSection MovieSceneSectionto, в который производится загрузка
@param AnimSequence Последовательность для загрузки
@param MovieScene MovieScene, куда производится загрузка
@param SkelMeshComponent Компонент скелетной сетки, в который производится загрузка.
@param InStartFrame Кадр для вставки анимации
@param bUseCustomAnimRange Если true, будет загружен определённый диапазон кадров из последовательности анимации
@param AnimStartRange Начальный кадр анимации в частоте кадров последовательности, с которого начинается загрузка; используется, если bUseCustomAnimRange имеет значение true
@param AnimEndRange Конечный кадр анимации в частоте кадров последовательности, до которого выполняется загрузка; используется, если bUseCustomAnimRange имеет значение true
@param TimeUnit Единица измерения для всех значений кадров и времени, либо в частоте отображения, либо в разрешении тактов
@param bKeyReduce Если true, выполняется уменьшение опорных кадров на основе погрешности; если false, то нет
@param Tolerance Погрешность, по которой опорные кадры будут удалены при их уменьшении; меньший допуск обычно означает удаление большего числа опорных кадров.
@param Interpolation Тип интерполяции клавиш для установки ключей, по умолчанию — EMovieSceneKeyInterpolation::SmartAuto
@param bResetControls Если true, все элементы управления будут сброшены до исходного значения в каждом кадре
@param bOntoSelectedControls Если true, анимация будет загружена только на выбранные элементы управления в регуляторе каркаса, в противном случае — на все элементы управления, кроме исключённых через маску
@return Возвращает значение true в случае успеха, иначе — false

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MovieSceneSection `` | `` UMovieSceneSection* `` | — | — |
| `` AnimSequence `` | `` UAnimSequence* `` | — | — |
| `` SkelMeshComp `` | `` USkeletalMeshComponent* `` | — | — |
| `` InStartFrame `` | `` FFrameNumber `` | — | — |
| `` bUseCustomAnimRange `` | `` bool `` | — | — |
| `` AnimStartRange `` | `` FFrameNumber `` | — | — |
| `` AnimEndRange `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` bKeyReduce `` | `` bool `` | — | `` false `` |
| `` Tolerance `` | `` float `` | — | `` 0.001000 `` |
| `` Interpolation `` | `` EMovieSceneKeyInterpolation `` | — | `` SmartAuto `` |
| `` bResetControls `` | `` bool `` | — | `` true `` |
| `` bOntoSelectedControls `` | `` bool `` | — | `` false `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:LoadAnimSequenceIntoControlRigSectionWithRange ``

## `` ControlRigSequencerEditorLibrary:MergeAnimLayers ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig | AnimationLayers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Indices `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:MergeAnimLayers ``

## `` ControlRigSequencerEditorLibrary:MergeAnimLayersWithSettings ``

Объединить указанные слои анимации в один слой. Объединит в слой анимации с наименьшим индексом
@param Indices Объединяемые индексы
@param MergeAnimLayerSettings Настройки с параметрами для каждого кадра или опорного кадра, а также опциями сокращения количества опорных кадров
@return Возвращает значение true при успешной операции, в противном случае — false

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig | Animation Layers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Indices `` | `` TArray<int32> `` | out, reference, const | — |
| `` MergeAnimLayerSettings `` | `` FMergeAnimLayerSettings `` | out, reference, const | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:MergeAnimLayersWithSettings ``

## `` ControlRigSequencerEditorLibrary:MirrorSelectedControls ``

Наложить выбранные элементы управления на отражённую позу

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:MirrorSelectedControls ``

## `` ControlRigSequencerEditorLibrary:MirrorUnselectedControls ``

Наложить элементы без выбора управления на отражённую позу

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:MirrorUnselectedControls ``

## `` ControlRigSequencerEditorLibrary:MoveConstraintKey ``

Переместить активный опорный кадр ограничения в открытый в настоящее время Sequencer
@param InConstraint Ограничение, чей опорный кадр следует сместить
@param ConstraintSection Секция, где содержится опорный кадр ограничения
@param InTime Исходное время опорного кадра ограничения
@param InNewTime Новое время для опорного кадра ограничения
@param TimeUnit Единица измерения для частоты отображения или тактового разрешения.
@return Возвращает значение false, в случае ошибки функции. Например, ошибка возникает при отсутствии в этот момент опорного кадра или при недопустимом новом времени

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Constraint `` | `` UTickableConstraint* `` | — | — |
| `` ConstraintSection `` | `` UMovieSceneSection* `` | — | — |
| `` InTime `` | `` FFrameNumber `` | — | — |
| `` InNewTime `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:MoveConstraintKey ``

## `` ControlRigSequencerEditorLibrary:MoveControlRigSpace ``

Переместить опорный кадр пространства регулятора каркаса для элемента управления в указанное время к новому значению времени. При этом также будут перемещены все опорные кадры регулятора каркаса в границах переключения этого пространства.

@param InSequence Последовательность для установки пространства
@param InControlRig ControlRig с элементом управления
@param InControlName Название элемента управления
@param InTime Исходное время опорного кадра пространства
@param InNewTime Новое время для опорного кадра пространства
@param TimeUnit Единица измерения для частоты отображения или тактового разрешения.
@return Возвращает значение false в случае ошибки функции. Например, ошибка возникает при отсутствии в этот момент опорного кадра

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` ULevelSequence* `` | — | — |
| `` InControlRig `` | `` UControlRig* `` | — | — |
| `` InControlName `` | `` FName `` | — | — |
| `` InTime `` | `` FFrameNumber `` | — | — |
| `` InNewTime `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:MoveControlRigSpace ``

## `` ControlRigSequencerEditorLibrary:OpenPoseLibraryTab ``

Открывает панель библиотеки поз Регулятора каркаса.

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:OpenPoseLibraryTab ``

## `` ControlRigSequencerEditorLibrary:RecreateControlRigWithNewSettings ``

Создать повторно дорожку регулятора каркаса с новыми настройками

@param InTrack Создаваемая дорожка регулятора каркаса
@param InSettingsToOverride Ассоциативный массив строк названий и значений публичных переменных, которые должны быть применены к регулятору.

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTrack `` | `` UMovieSceneControlRigParameterTrack* `` | — | — |
| `` InSettingsToOverride `` | `` TMap<FName,FString> `` | out, reference, const | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:RecreateControlRigWithNewSettings ``

## `` ControlRigSequencerEditorLibrary:RenameControlRigControlChannels ``

Переименование каналов Регулятора каркаса в Sequencer на указанные новые имена элементов управления, которые должны присутствовать в Регуляторе каркаса
@param InSequence Последовательность для переименования элементов управления
@param InControlRig Регулятор каркаса для переименования элементов управления
@param InOldControlNames Имя старых каналов управления Регулятором каркаса для изменения. Будет заменено на соответствующее имя в массиве InNewControlNames
@param InNewControlNames  Имя новых каналов Регулятора каркаса
@return Возвращает значение true, если функция успешно выполняется, в противном случае возвращает false: это может произойти, если размеры массивов имён не совпадают или если какие-либо из новых имён элементов управления будут недействительны

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` ULevelSequence* `` | — | — |
| `` InControlRig `` | `` UControlRig* `` | — | — |
| `` InOldControlNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` InNewControlNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:RenameControlRigControlChannels ``

## `` ControlRigSequencerEditorLibrary:ReorderAnimLayers ``

Перемещение слоя анимации в новый индекс, это также меняет порядок расчёта
@param OldIndex Старый индекс, в котором существует слой анимации, не может быть нулевым, не может перемещать базовый слой
@param NewIndex Новый, в котором существует слой анимации, не может быть нулевым, не может перемещаться в базовый слой.
@return Возвращает true при успешной операции, в противном случае — false; например, если индексы недействительны или если вы пытаетесь переместить базовый слой

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig | Animation Layers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OldIndex `` | `` int32 `` | — | — |
| `` NewIndex `` | `` int32 `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:ReorderAnimLayers ``

## `` ControlRigSequencerEditorLibrary:ReplaceControlRig ``

Заменить регулятор каркаса на дорожке новым. При этом он будет принадлежать такой дорожке
@param InControlRigTrack ControlRigTrack для замены
@param NewControlRig ControlRig для добавления на дорожку
@return Возврат true, если функция выполняется успешно, в противном случае — false

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControlRigTrack `` | `` UMovieSceneTrack* `` | — | — |
| `` NewControlRig `` | `` UControlRig* `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:ReplaceControlRig ``

## `` ControlRigSequencerEditorLibrary:SelectMirroredControls ``

Выбрать отражённые элементы управления в текущей выделенной области

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SelectMirroredControls ``

## `` ControlRigSequencerEditorLibrary:SetConstraintActiveKey ``

Задать активный опорный кадр ограничения в открытом в настоящее время Sequencer
@param InConstraint Ограничение для задания опорного кадра
@param bActive Является активным
@param FrameTime Время задания значения
@param TimeUnit Единица параметров времени, в виде частоты отображения или тактового разрешения
@return Возвращает значение true, если передача ограничения задаётся со значением, иначе — false. Этого нельзя делать, если значение будет таким же.

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InConstraint `` | `` UTickableConstraint* `` | — | — |
| `` bActive `` | `` bool `` | — | — |
| `` InFrame `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetConstraintActiveKey ``

## `` ControlRigSequencerEditorLibrary:SetControlRigApplyMode ``

Задать применение режима Регулятором каркаса с прямой кинематикой
@param InControlRig Регулятор каркаса для установки
@param InApplyMode Задать режим EControlRigFKRigExecuteMode (замена, добавка или прямое воздействие)
@return Возвращает true, если режим установлен, не может быть установлен, если Регулятор каркаса не поддерживает эти режимы, которые в настоящее время поддерживает только Регулятор каркаса с прямой кинематикой.

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControlRig `` | `` UControlRig* `` | — | — |
| `` InApplyMode `` | `` EControlRigFKRigExecuteMode `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetControlRigApplyMode ``

## `` ControlRigSequencerEditorLibrary:SetControlRigLayeredMode ``

Преобразовать дорожку регулятора каркаса в абсолютный или послойный каркас

@param InTrack Преобразуемая дорожка регулятора каркаса
@param bSetIsLayered Если true, преобразовать в послойный, а если false, то в абсолютный

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTrack `` | `` UMovieSceneControlRigParameterTrack* `` | — | — |
| `` bSetIsLayered `` | `` bool `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetControlRigLayeredMode ``

## `` ControlRigSequencerEditorLibrary:SetControlRigPriorityOrder ``

Задать порядок приоритетов Регулятора каркаса

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTrack `` | `` UMovieSceneTrack* `` | — | — |
| `` PriorityOrder `` | `` int32 `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetControlRigPriorityOrder ``

## `` ControlRigSequencerEditorLibrary:SetControlRigSpace ``

Задать опорный кадр пространства Control Rig для элемента управления в указанное время. Если пространство совпадает с текущим, опорный кадр установлен не будет.

@param InSequence Последовательность для установки пространства
@param InControlRig ControlRig с элементом управления
@param InControlName Название элемента управления
@param InSpaceKey  Новое пространство элемента управления
@param InTime Время для изменения пространства.
@param TimeUnit Единица измерения InTime для частоты отображения или разрешения такта

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` ULevelSequence* `` | — | — |
| `` InControlRig `` | `` UControlRig* `` | — | — |
| `` InControlName `` | `` FName `` | — | — |
| `` InSpaceKey `` | `` FRigElementKey `` | out, reference, const | — |
| `` InTime `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetControlRigSpace ``

## `` ControlRigSequencerEditorLibrary:SetControlRigWorldTransform ``

Задать трансформацию мира элемента управления ControlRig в указанное время
@param LevelSequence Активная последовательность, для которой проводится преобразование. Значение должно быть загружено в редактор уровней.
@param ControlRig Аниматор
@param ControlName Имя элемента управления
@param Frame Время трансформации
@param WorldTransform Задаваемое преобразование мира
@param TimeUnit Единица измерения значений кадра, т. е. частоты отображения или тактового разрешения
@param bSetKey Нужно ли задавать ключ.

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` WorldTransform `` | `` FTransform `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` bSetKey `` | `` bool `` | — | `` true `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetControlRigWorldTransform ``

## `` ControlRigSequencerEditorLibrary:SetControlRigWorldTransforms ``

Задать преобразование мира элемента управления ControlRig в указанные значения времени.
@param LevelSequence Активная последовательность, для которой проводится преобразование. Значение должно быть загружено в редактор уровней.
@param ControlRig Регулятор каркаса
@param ControlName Имя элемента управления
@param Frames Значения времени преобразования
@oaram WorldTransform Задаваемое преобразование мира
@param TimeUnit Единица измерения значений кадра, т. е. частоты отображения или тактового разрешения

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` WorldTransforms `` | `` TArray<FTransform> `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetControlRigWorldTransforms ``

## `` ControlRigSequencerEditorLibrary:SetControlsMask ``

Задать маску элементов управления для заданных ControlNames

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSection `` | `` UMovieSceneSection* `` | — | — |
| `` ControlNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` bVisible `` | `` bool `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetControlsMask ``

## `` ControlRigSequencerEditorLibrary:SetInteraction ``

Задаёт состояние взаимодействия для следующих функций SetLocalControlRig* (по умолчанию значение False).
@param bIsInteracting Если True, функции SetLocalControlRig* будут обрабатываться так, как если бы ControlRig реагировал на события взаимодействия.

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsInteracting `` | `` bool `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetInteraction ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigBool ``

Установить логическое значение для управления ControlRig в конкретный момент времени
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно быть управлением с логическим значением
@param Frame Время для установки значения
@param Value Устанавливаемое значение
@param TimeUnit Единица времени для значений кадра, либо в частоте отображения, либо в разрешении такта
@param bSetKey Если true, установить ключ, если нет, просто установить значение

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` Value `` | `` bool `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` bSetKey `` | `` bool `` | — | `` true `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigBool ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigBools ``

Установить логические значения запятой для управления ControlRig в конкретные моменты времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно иметь логическое значение
@param Frames Время для установки значений
@param Values Устанавливаемые значения для этого времени
@param TimeUnit Единица времени для значений кадра, либо в частоте отображения, либо в разрешении такта

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` Values `` | `` TArray<bool> `` | const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigBools ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigEulerTransform ``

Установить значение EulerTransform для управления ControlRig в конкретный момент времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно быть управлением типа EulerTransform.
@param Frame Время для установки значения
@param Value Устанавливаемое значение
@param TimeUnit Unit для значений кадра, либо в частоте отображения, либо в разрешении такта
@param bSetKey Если true, установить ключ, если нет, просто установить значение

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` Value `` | `` FEulerTransform `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` bSetKey `` | `` bool `` | — | `` true `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigEulerTransform ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigEulerTransforms ``

Установить значения EulerTransform для управления ControlRig в конкретные моменты времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно быть управлением типа EulerTransform.
@param Frames Время для установки значений
@param Values Устанавливаемые значения для этого времени
@param TimeUnit Единица времени для значений кадра, либо в частоте отображения, либо в разрешении такта

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` Values `` | `` TArray<FEulerTransform> `` | const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigEulerTransforms ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigFloat ``

Установить значение с плавающей запятой для управления ControlRig в конкретный момент времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно быть управлением со значением с плавающей запятой.
@param Frame Время для установки значения
@param Value Устанавливаемое значение
@param TimeUnit Единица времени для значений кадра, либо в частоте отображения, либо в разрешении такта
@param bSetKey Если true, установить ключ, если нет, просто установить значение

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` Value `` | `` float `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` bSetKey `` | `` bool `` | — | `` true `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigFloat ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigFloats ``

Установить значения с плавающей запятой для управления ControlRig в конкретные моменты времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно иметь значение с плавающей запятой
@param Frames Время для установки значений
@param Values Устанавливаемые значения для этого времени
@param TimeUnit Единица времени для значений кадра, либо в частоте отображения, либо в разрешении такта

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` Values `` | `` TArray<float> `` | const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigFloats ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigInt ``

Установить целочисленное значение для управления ControlRig в конкретный момент времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно быть управлением с целочисленным значением.
@param Frame Время для установки значения
@param Value Устанавливаемое значение
@param TimeUnit Единица измерения для значений кадра, либо в частоте отображения, либо в разрешении такта
@param bSetKey Если true, установить опорный кадр, если нет, просто установить значение

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` Value `` | `` int32 `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` bSetKey `` | `` bool `` | — | `` true `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigInt ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigInts ``

Установить целочисленные значения запятой для управления ControlRig в конкретные моменты времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно иметь целочисленное значение
@param Frames Время для установки значений
@param Values Устанавливаемые значения для этого времени
@param TimeUnit Единица времени для значений кадра, либо в частоте отображения, либо в разрешении такта

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` Values `` | `` TArray<int32> `` | const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigInts ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigPosition ``

Установить значение положения для управления ControlRig в конкретный момент времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно быть управлением положения.
@param Frame Время для установки значения
@param Value Устанавливаемое значение
@param TimeUnit Единица времени для значений кадра, либо в частоте отображения, либо в разрешении такта
@param bSetKey Если true, установить опорный кадр, если нет, просто установить значение

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` Value `` | `` FVector `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` bSetKey `` | `` bool `` | — | `` true `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigPosition ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigPositions ``

Установить значения положения для управления ControlRig в конкретные моменты времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно быть управлением положения.
@param Frames Время для установки значений
@param Values Устанавливаемые значения для этого времени
@param TimeUnit Единица времени для значений кадра, либо в частоте отображения, либо в разрешении такта

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` Values `` | `` TArray<FVector> `` | const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigPositions ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigRotator ``

Установить значение вращателя для управления ControlRig в конкретный момент времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно быть управлением вращателя.
@param Frame Время для установки значения
@param Value Устанавливаемое значение
@param TimeUnit Единица времени для значений кадра, либо в частоте отображения, либо в разрешении такта
@param bSetKey Если true, установить опорный кадр, если нет, просто установить значение

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` Value `` | `` FRotator `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` bSetKey `` | `` bool `` | — | `` true `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigRotator ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigRotators ``

Установить значения вращателя для управления ControlRig в конкретные моменты времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно быть управлением вращателя.
@param Frames Время для установки значений
@param Values Устанавливаемые значения для этого времени
@param TimeUnit Единица времени для значений кадра, либо в частоте отображения, либо в разрешении такта

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` Values `` | `` TArray<FRotator> `` | const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigRotators ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigScale ``

Установить значение масштаба для управления ControlRig в конкретный момент времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно быть управлением масштаба.
@param Frame Время для установки значения
@param Value Устанавливаемое значение
@param TimeUnit Единица времени для значений кадра, либо в частоте отображения, либо в разрешении такта
@param bSetKey Если true, установить опорный кадр, если нет, просто установить значение

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` Value `` | `` FVector `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` bSetKey `` | `` bool `` | — | `` true `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigScale ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigScales ``

Установить значения масштаба для управления ControlRig в конкретные моменты времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно быть управлением масштаба.
@param Frames Время для установки значений
@param Values Устанавливаемые значения для этого времени
@param TimeUnit Единица времени для значений кадра, либо в частоте отображения, либо в разрешении такта

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` Values `` | `` TArray<FVector> `` | const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigScales ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigTransform ``

Установить значение преобразования для управления ControlRig в конкретный момент времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно быть управлением преобразования.
@param Frame Время для установки значения
@param Value Устанавливаемое значение
@param TimeUnit Unit для значений кадра, либо в частоте отображения, либо в разрешении такта
@param bSetKey Если true, установить опорный кадр, если нет, просто установить значение

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` Value `` | `` FTransform `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` bSetKey `` | `` bool `` | — | `` true `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigTransform ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigTransformNoScale ``

Установить значение TransformNoScale для управления ControlRig в конкретный момент времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно быть управлением типа TransformNoScale.
@param Frame Время для установки значения
@param Value Устанавливаемое значение
@param TimeUnit Единица времени для значений кадра, либо в частоте отображения, либо в разрешении такта
@param bSetKey Если true, установить опорный кадр, если нет, просто установить значение

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` Value `` | `` FTransformNoScale `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` bSetKey `` | `` bool `` | — | `` true `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigTransformNoScale ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigTransformNoScales ``

Установить значения TransformNoScale для управления ControlRig в конкретные моменты времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно быть управлением типа TransformNoScale.
@param Frames Время для установки значений
@param Values Устанавливаемые значения для этого времени
@param TimeUnit Единица времени для значений кадра, либо в частоте отображения, либо в разрешении такта

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` Values `` | `` TArray<FTransformNoScale> `` | const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigTransformNoScales ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigTransforms ``

Установить значения преобразования для управления ControlRig в конкретные моменты времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно быть управлением преобразования.
@param Frames Время для установки значений
@param Values Устанавливаемые значения для этого времени
@param TimeUnit Единица времени для значений кадра, либо в частоте отображения, либо в разрешении такта

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` Values `` | `` TArray<FTransform> `` | const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigTransforms ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigVector2D ``

Установить значение Vector2D для управления ControlRig в конкретный момент времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно быть управлением типа Vector2D.
@param Frame Время для установки значения
@param Устанавливаемое значение
@param TimeUnit Единица времени для значений кадра, либо в частоте отображения, либо в разрешении такта
@param bSetKey Если true, установить опорный кадр, если нет, просто установить значение

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frame `` | `` FFrameNumber `` | — | — |
| `` Value `` | `` FVector2D `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` bSetKey `` | `` bool `` | — | `` true `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigVector2D ``

## `` ControlRigSequencerEditorLibrary:SetLocalControlRigVector2Ds ``

Установить значения Vector2D для управления ControlRig в конкретные моменты времени.
@param LevelSequence Активная последовательность для установки значения
@param ControlRig Регулятор каркаса
@param ControlName Имя управления, должно быть управлением типа Vector2D.
@param Frames Время для установки значений
@param Values Устанавливаемые значения для этого времени
@param TimeUnit Единица времени для значений кадра, либо в частоте отображения, либо в разрешении такта

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` ControlName `` | `` FName `` | — | — |
| `` Frames `` | `` TArray<FFrameNumber> `` | out, reference, const | — |
| `` Values `` | `` TArray<FVector2D> `` | const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SetLocalControlRigVector2Ds ``

## `` ControlRigSequencerEditorLibrary:ShowAllControls ``

Показывает все элементы управления в выбранной секции

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSection `` | `` UMovieSceneSection* `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:ShowAllControls ``

## `` ControlRigSequencerEditorLibrary:SmartReduce ``

Запустить новый фильтр умного упрощения на указанной секции регулятора каркаса в текущем открытом видеоряде. Обратите внимание, что существующие
функции, такие как LoadAnimSequenceIntoControlRigSection и BakeToControlRig, по-прежнему будут использовать старый алгоритм уменьшения количества опорных кадров,
поэтому, если вы хотите прописать, а затем уменьшить количество опорных кадров с помощью новой функции, установите false для параметра bKeyReduce с этими функциями,
но потом вызовите эти функции.
@param ReduceParams Параметры уменьшения количества опорных кадров
@param MovieSceneSection Секция регулятора каркаса, в которой мы хотим выполнить уменьшение
@return Возвращает true в случае успешного выполнения, в противном случае — false

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ReduceParams `` | `` FSmartReduceParams `` | out | — |
| `` MovieSceneSection `` | `` UMovieSceneSection* `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SmartReduce ``

## `` ControlRigSequencerEditorLibrary:SnapControlRig ``

Выполнить операцию привязки дочерних элементов к родительскому.
@param LevelSequence Активная последовательность для привязки
@param StartFrame Начало привязки
@param EndFrame Конец привязки
@param ChildrenToSnap Дочерние объекты, которые привязываются и получают ключи. Должны находиться в активном Sequencer в редакторе уровней
@param ParentToSnap Родительский элемент для привязки. При анимации необходимо поместить в активный Sequencer в редакторе уровней
@param SnapSettings Используемые настройки
@param TimeUnit Единица измерения для значений кадров, либо в частоте отображения, либо в разрешении такта
@param Возвращает true в случае успеха

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` StartFrame `` | `` FFrameNumber `` | — | — |
| `` EndFrame `` | `` FFrameNumber `` | — | — |
| `` ChildrenToSnap `` | `` FControlRigSnapperSelection `` | out, reference, const | — |
| `` ParentToSnap `` | `` FControlRigSnapperSelection `` | out, reference, const | — |
| `` SnapSettings `` | `` UControlRigSnapSettings* `` | const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SnapControlRig ``

## `` ControlRigSequencerEditorLibrary:SpaceCompensate ``

Компенсировать пространства в заданное время для заданного регулятора каркаса
@param InControlRig Регулятор каркаса, где выполняется компенсация
@param InTime  Время, для которого ищется компенсируемый ключ пространства
@param TimeUnit Единица измерения InTime
@return Возвращает false, если функцию не удаётся выполнить

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InControlRig `` | `` UControlRig* `` | — | — |
| `` InTime `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:SpaceCompensate ``

## `` ControlRigSequencerEditorLibrary:TweenControlRig ``

Выполните операцию «Переход» в текущее активное время Sequencer (должна быть включена видимость).
@param LevelSequence Функция LevelSequence, загружаемая в редактор
@param ControlRig Регулятор каркаса, для которого будет выполнен переход.
@param TweenValue Используемое значение перехода, диапазон от -1 (смешивание с предыдущим) до 1 (смешивание со следующим)

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` ControlRig `` | `` UControlRig* `` | — | — |
| `` TweenValue `` | `` float `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:TweenControlRig ``

## `` ControlRigSequencerEditorLibrary:ZeroTransforms ``

Сбросить преобразования до значений по умолчанию. Как правило это нулевые значения, при этом они могут быть и ненулевыми, если начальные значения уже имеются
      @param bSelectionOnly Только для регуляторов каркаса с выбранными элементами управления
      @param bIncludeChannels Включить каналы в дополнение к родительскому контролю

Результат — `` void ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSelectionOnly `` | `` bool `` | — | — |
| `` bIncludeChannels `` | `` bool `` | — | — |

`` /Script/ControlRigEditor.ControlRigSequencerEditorLibrary:ZeroTransforms ``

## `` MovieSceneScriptingConstraintChannel:AddKey ``

Добавить опорный кадр в этот канал. Этот параметр инициирует новый опорный кадр и возвращает ссылку на него.
@param        InTime                  Кадр, на который должен наложиться этот опорный кадр. Учитывает TimeUnit, определяя этот параметр как частоту отображения кадров или тактовое разрешение кадров.
@param        NewValue                Значение, с которым должен быть создан этот опорный кадр.
@param        SubFrame                Дополнительный (0–1) ограниченный субкадр, в который будет помещён этот опорный кадр. Игнорируется, если в TimeUnit установлено значение "Тактовое разрешение".
@param        TimeUnit                 Единица измерения InTime для частоты отображения кадров или тактового разрешения кадров.
@return       Возвращает опорный кадр, который был создан с заданными значениями в заданное время.

Результат — `` UMovieSceneScriptingConstraintChannelKey* ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTime `` | `` FFrameNumber `` | const | — |
| `` NewValue `` | `` bool `` | — | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.MovieSceneScriptingConstraintChannel:AddKey ``

## `` MovieSceneScriptingConstraintChannel:EvaluateKeys ``

Получает прописанные ключи в этом канале.
@return       Массив значений, которые хранятся в этом канале.
                      Возвращает прописанные ключи в указанном диапазоне.

Результат — `` TArray<bool> ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Range `` | `` FSequencerScriptingRange `` | — | — |
| `` FrameRate `` | `` FFrameRate `` | — | — |

`` /Script/ControlRigEditor.MovieSceneScriptingConstraintChannel:EvaluateKeys ``

## `` MovieSceneScriptingConstraintChannel:GetConstraint ``

@return Получение ограничение с тактами, связанное с этим каналом

Результат — `` UTickableConstraint* ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/ControlRigEditor.MovieSceneScriptingConstraintChannel:GetConstraint ``

## `` MovieSceneScriptingConstraintChannel:GetDefault ``

Получить значение по умолчанию для этого канала, которое будет использоваться при отсутствии опорных кадров. Только действительное
значение, если HasDefault() возвращает значение true.

Результат — `` bool ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.MovieSceneScriptingConstraintChannel:GetDefault ``

## `` MovieSceneScriptingConstraintChannel:GetKeys ``

Получает все ключи в этом канале.
@return       Массив элементов типа UMovieSceneScriptingConstraintChannelKeys, которые хранятся в этом канале.
                      Возвращает все ключи, даже если они обрезаны границами владеющей секции или находятся за пределами текущего диапазона воспроизведения последовательности.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.MovieSceneScriptingConstraintChannel:GetKeys ``

## `` MovieSceneScriptingConstraintChannel:GetKeysByIndex ``

Получает опорные кадры в этом канале, указанные определённым индексом.
@Indices  Индексы для получения опорных кадров
@return       Массив UMovieSceneScriptingKey, содержащихся в этом канале.
                      Возвращает все опорные кадры, указанные индексами, даже если они выходят за пределы диапазона.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Indices `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/ControlRigEditor.MovieSceneScriptingConstraintChannel:GetKeysByIndex ``

## `` MovieSceneScriptingConstraintChannel:HasDefault ``

@return Возвращает: "Для этого канала установлено значение по умолчанию?"

Результат — `` bool ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.MovieSceneScriptingConstraintChannel:HasDefault ``

## `` MovieSceneScriptingConstraintChannel:RemoveDefault ``

Удалить значение этого канала по умолчанию, из-за которого канал ни на что не влияет при отсутствии опорных кадров

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/ControlRigEditor.MovieSceneScriptingConstraintChannel:RemoveDefault ``

## `` MovieSceneScriptingConstraintChannel:RemoveKey ``

Удаляет указанный опорный кадр. Ничего не происходит, если опорный кадр не указан или принадлежит другому каналу.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` UMovieSceneScriptingKey* `` | — | — |

`` /Script/ControlRigEditor.MovieSceneScriptingConstraintChannel:RemoveKey ``

## `` MovieSceneScriptingConstraintChannel:SetDefault ``

Задать значение по умолчанию для этого канала, которое будет использоваться при отсутствии опорных кадров.
Автоматически задаёт для bHasDefaultValue значение true.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDefaultValue `` | `` bool `` | — | — |

`` /Script/ControlRigEditor.MovieSceneScriptingConstraintChannel:SetDefault ``

## `` MovieSceneScriptingConstraintChannel:Transform ``

Преобразует ключи времени канала по смещению, масштабу и центральной точке
@param       OffsetFrame         Величина смещения ключей
@param       Scale           Величина изменения масштаба ключей
@param       PivotFrame          Центральный кадр при изменении масштаба ключей
@param   ScriptingRange  Временной диапазон преобразуемых ключей
@param       TimeUnit                Единица измерения OffsetFrame, PivotFrame или ScriptingRange - кадры частоты отображения или тактовое разрешение.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OffsetFrame `` | `` FFrameNumber `` | — | — |
| `` Scale `` | `` double `` | — | — |
| `` PivotFrame `` | `` FFrameNumber `` | — | — |
| `` ScriptingRange `` | `` FSequencerScriptingRange `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.MovieSceneScriptingConstraintChannel:Transform ``

## `` MovieSceneScriptingConstraintChannelKey:GetTime ``

Получает время для этого опорного кадра из канала-владельца.
@param TimeUnit       Возвращать время в величинах частоты отображения кадров (возможно, со значением промежуточных кадров) или тактового разрешения без значений субкадров?
@return                       Возвращает время этого опорного кадра, который объединяет номер кадра и субкадр, на котором он находится. Значение субкадра будет равно нулю, если запросить тактовое разрешение.

Результат — `` FFrameTime ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.MovieSceneScriptingConstraintChannelKey:GetTime ``

## `` MovieSceneScriptingConstraintChannelKey:GetValue ``

Получает значение для этого ключа от канала-владельца.
@return       Опорный кадр ограничения.

Результат — `` bool ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.MovieSceneScriptingConstraintChannelKey:GetValue ``

## `` MovieSceneScriptingConstraintChannelKey:SetTime ``

Задаёт время этого опорного кадра в канале-владельце. Заменяет любой существующий опорный кадр в соответствующем кадре в этом канале.
@param NewFrameNumber В какой кадр будет перемещён опорный кадр? Единица измерения времени задаётся в TimeUnit.
@param SubFrame               К какому субкадру нужно перейти, если в качестве величины времени используется частота отображения? Ограничено диапазоном (0–1). Игнорируется, если в TimeUnit установлено значение Tick Resolution ("Тактовое разрешение").
@param TimeUnit               Интерпретировать NewFrameNumber в величинах частоты отображения кадров или тактового разрешения?

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFrameNumber `` | `` FFrameNumber `` | out, reference, const | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.MovieSceneScriptingConstraintChannelKey:SetTime ``

## `` MovieSceneScriptingConstraintChannelKey:SetValue ``

Задаёт значение для этого ключа, отражая его в канале-владельце.
@param InNewValue     Опорный кадр ограничения

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` bool `` | out, reference, const | — |

`` /Script/ControlRigEditor.MovieSceneScriptingConstraintChannelKey:SetValue ``

## `` MovieSceneScriptingSpaceChannel:AddKey ``

Добавить опорный кадр в этот канал. Этот параметр инициирует новый опорный кадр и возвращает ссылку на него.
@param        InTime                  Кадр, на который должен наложиться этот опорный кадр. Учитывает TimeUnit, определяя этот параметр как частоту отображения кадров или тактовое разрешение кадров.
@param        NewValue                Значение, с которым должен быть создан этот опорный кадр.
@param        SubFrame                Дополнительный (0–1) ограниченный субкадр, в который будет помещён этот опорный кадр. Игнорируется, если в TimeUnit установлено значение "Тактовое разрешение".
@param        TimeUnit                 Единица измерения InTime для частоты отображения кадров или тактового разрешения кадров.
@return       Возвращает опорный кадр, который был создан с заданными значениями в заданное время.

Результат — `` UMovieSceneScriptingSpaceChannelKey* ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTime `` | `` FFrameNumber `` | const | — |
| `` NewValue `` | `` FMovieSceneControlRigSpaceBaseKey `` | — | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.MovieSceneScriptingSpaceChannel:AddKey ``

## `` MovieSceneScriptingSpaceChannel:EvaluateKeys ``

Получает прописанные ключи в этом канале.
@return       Массив значений, которые хранятся в этом канале.
                      Возвращает прописанные ключи в указанном диапазоне.

Результат — `` TArray<FMovieSceneControlRigSpaceBaseKey> ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ScriptingRange `` | `` FSequencerScriptingRange `` | — | — |
| `` FrameRate `` | `` FFrameRate `` | — | — |

`` /Script/ControlRigEditor.MovieSceneScriptingSpaceChannel:EvaluateKeys ``

## `` MovieSceneScriptingSpaceChannel:GetDefault ``

Получить значение по умолчанию для этого канала, которое будет использоваться при отсутствии опорных кадров. Только действительное
значение, если HasDefault() возвращает значение true.

Результат — `` FMovieSceneControlRigSpaceBaseKey ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.MovieSceneScriptingSpaceChannel:GetDefault ``

## `` MovieSceneScriptingSpaceChannel:GetKeys ``

Получает все ключи в этом канале.
@return       Массив элементов типа UMovieSceneScriptingSpaceChannelKeys, которые хранятся в этом канале.
                      Возвращает все ключи, даже если они обрезаны границами владеющей секции или находятся за пределами текущего диапазона воспроизведения последовательности.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.MovieSceneScriptingSpaceChannel:GetKeys ``

## `` MovieSceneScriptingSpaceChannel:GetKeysByIndex ``

Получает опорные кадры в этом канале, указанные определённым индексом.
@Indices  Индексы для получения опорных кадров
@return       Массив UMovieSceneScriptingKey, содержащихся в этом канале.
                      Возвращает все опорные кадры, указанные индексами, даже если они выходят за пределы диапазона.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Indices `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/ControlRigEditor.MovieSceneScriptingSpaceChannel:GetKeysByIndex ``

## `` MovieSceneScriptingSpaceChannel:HasDefault ``

@return Возвращает: "Для этого канала установлено значение по умолчанию?"

Результат — `` bool ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.MovieSceneScriptingSpaceChannel:HasDefault ``

## `` MovieSceneScriptingSpaceChannel:RemoveDefault ``

Удалить значение этого канала по умолчанию, из-за которого канал ни на что не влияет при отсутствии опорных кадров

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/ControlRigEditor.MovieSceneScriptingSpaceChannel:RemoveDefault ``

## `` MovieSceneScriptingSpaceChannel:RemoveKey ``

Удаляет указанный опорный кадр. Ничего не происходит, если опорный кадр не указан или принадлежит другому каналу.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` UMovieSceneScriptingKey* `` | — | — |

`` /Script/ControlRigEditor.MovieSceneScriptingSpaceChannel:RemoveKey ``

## `` MovieSceneScriptingSpaceChannel:SetDefault ``

Задать значение по умолчанию для этого канала, которое будет использоваться при отсутствии опорных кадров.
Автоматически задаёт для bHasDefaultValue значение true.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDefaultValue `` | `` FMovieSceneControlRigSpaceBaseKey `` | — | — |

`` /Script/ControlRigEditor.MovieSceneScriptingSpaceChannel:SetDefault ``

## `` MovieSceneScriptingSpaceChannel:Transform ``

Преобразует ключи времени канала по смещению, масштабу и центральной точке
@param       OffsetFrame         Величина смещения ключей
@param       Scale           Величина изменения масштаба ключей
@param       PivotFrame          Центральный кадр при изменении масштаба ключей
@param   ScriptingRange  Временной диапазон преобразуемых ключей
@param       TimeUnit                Единица измерения OffsetFrame, PivotFrame или ScriptingRange - кадры частоты отображения или тактовое разрешение.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OffsetFrame `` | `` FFrameNumber `` | — | — |
| `` Scale `` | `` double `` | — | — |
| `` PivotFrame `` | `` FFrameNumber `` | — | — |
| `` ScriptingRange `` | `` FSequencerScriptingRange `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.MovieSceneScriptingSpaceChannel:Transform ``

## `` MovieSceneScriptingSpaceChannelKey:GetTime ``

Получает время для этого опорного кадра из канала-владельца.
@param TimeUnit       Возвращать время в величинах частоты отображения кадров (возможно, со значением промежуточных кадров) или тактового разрешения без значений субкадров?
@return                       Возвращает время этого опорного кадра, который объединяет номер кадра и субкадр, на котором он находится. Значение субкадра будет равно нулю, если запросить тактовое разрешение.

Результат — `` FFrameTime ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.MovieSceneScriptingSpaceChannelKey:GetTime ``

## `` MovieSceneScriptingSpaceChannelKey:GetValue ``

Получает значение для этого ключа от канала-владельца.
@return Опорный кадр пространства

Результат — `` FMovieSceneControlRigSpaceBaseKey ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ControlRigEditor.MovieSceneScriptingSpaceChannelKey:GetValue ``

## `` MovieSceneScriptingSpaceChannelKey:SetTime ``

Задаёт время этого опорного кадра в канале-владельце. Заменяет любой существующий опорный кадр в соответствующем кадре в этом канале.
@param NewFrameNumber В какой кадр будет перемещён опорный кадр? Единица измерения времени задаётся в TimeUnit.
@param SubFrame               К какому субкадру нужно перейти, если в качестве величины времени используется частота отображения? Ограничено диапазоном (0–1). Игнорируется, если в TimeUnit установлено значение Tick Resolution ("Тактовое разрешение").
@param TimeUnit               Интерпретировать NewFrameNumber в величинах частоты отображения кадров или тактового разрешения?

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFrameNumber `` | `` FFrameNumber `` | out, reference, const | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/ControlRigEditor.MovieSceneScriptingSpaceChannelKey:SetTime ``

## `` MovieSceneScriptingSpaceChannelKey:SetValue ``

Задаёт значение для этого ключа, отражая его в канале-владельце.
@param bNewValue Новое задаваемое значение.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` FMovieSceneControlRigSpaceBaseKey `` | out, reference, const | — |

`` /Script/ControlRigEditor.MovieSceneScriptingSpaceChannelKey:SetValue ``

