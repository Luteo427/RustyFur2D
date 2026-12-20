# PCG

[Все модули](README.md)

## `` OnPCGGraphCancelledExternal__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PCGComponent `` | `` UPCGComponent* `` | — | — |

`` /Script/PCG.OnPCGGraphCancelledExternal__DelegateSignature ``

## `` OnPCGGraphCleanedExternal__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PCGComponent `` | `` UPCGComponent* `` | — | — |

`` /Script/PCG.OnPCGGraphCleanedExternal__DelegateSignature ``

## `` OnPCGGraphGeneratedExternal__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PCGComponent `` | `` UPCGComponent* `` | — | — |

`` /Script/PCG.OnPCGGraphGeneratedExternal__DelegateSignature ``

## `` OnPCGGraphStartGeneratingExternal__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PCGComponent `` | `` UPCGComponent* `` | — | — |

`` /Script/PCG.OnPCGGraphStartGeneratingExternal__DelegateSignature ``

## `` OnPCGLinkClearedExternal__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PCGComponent `` | `` UPCGComponent* `` | — | — |
| `` NewOwner `` | `` UObject* `` | — | — |

`` /Script/PCG.OnPCGLinkClearedExternal__DelegateSignature ``

## `` PCGAddComponentSettings:CanEditActorReference ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Protected, EditorOnly, Const.

`` /Script/PCG.PCGAddComponentSettings:CanEditActorReference ``

## `` PCGAssetExporter:BP_ExportToAsset ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — RequiredAPI, Native, Event, Protected, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Asset `` | `` UPCGDataAsset* `` | — | — |

`` /Script/PCG.PCGAssetExporter:BP_ExportToAsset ``

## `` PCGAssetExporter:BP_GetAssetType ``

Возвращает подтип ресурса данных PCG, сгенерированный процессом Level To Asset (От уровня к ресурсу). Переопределить это в экземплярах, где вы не собираетесь использовать базовый класс по умолчанию.

Результат — `` TSubclassOf<UPCGDataAsset> ``.

Флаги — RequiredAPI, Native, Event, Protected, BlueprintEvent, Const.

`` /Script/PCG.PCGAssetExporter:BP_GetAssetType ``

## `` PCGAssetExporterUtils:CreateAsset ``

Экспортирует ресурс из заданного экспортёра. При вызове этой функции экспортёр должен суметь создать собственные данные и как таковой уже должен иметь нужную информацию (мир и проч.) перед вызовом этого метода.

Результат — `` UPackage* ``.

Категория — PCG|IO.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Exporter `` | `` UPCGAssetExporter* `` | — | — |
| `` Parameters `` | `` FPCGAssetExporterParameters `` | — | `` () `` |

`` /Script/PCG.PCGAssetExporterUtils:CreateAsset ``

## `` PCGAssetExporterUtils:UpdateAssets ``

Обновляет ресурсы на основе встроенного в них инструмента экспорта и метаданных.

Результат — `` void ``.

Категория — PCG|IO.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PCGAssets `` | `` TArray<FAssetData> `` | out, reference, const | — |
| `` Parameters `` | `` FPCGAssetExporterParameters `` | — | `` () `` |

`` /Script/PCG.PCGAssetExporterUtils:UpdateAssets ``

## `` PCGAttributePropertySelectorBlueprintHelpers:CopyAndFixLast ``

В метаданных движка назначение этой функции не описано.

Результат — `` FPCGAttributePropertyInputSelector ``.

Категория — PCG|PCGAttributePropertySelector.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Selector `` | `` FPCGAttributePropertyInputSelector `` | out, reference, const | — |
| `` InData `` | `` UPCGData* `` | const | — |

`` /Script/PCG.PCGAttributePropertySelectorBlueprintHelpers:CopyAndFixLast ``

## `` PCGAttributePropertySelectorBlueprintHelpers:CopyAndFixSource ``

В метаданных движка назначение этой функции не описано.

Результат — `` FPCGAttributePropertyOutputSelector ``.

Категория — PCG|PCGAttributePropertySelector.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputSelector `` | `` FPCGAttributePropertyOutputSelector `` | out, reference, const | — |
| `` InputSelector `` | `` FPCGAttributePropertyInputSelector `` | out, reference, const | — |
| `` InOptionalData `` | `` UPCGData* `` | const | `` None `` |

`` /Script/PCG.PCGAttributePropertySelectorBlueprintHelpers:CopyAndFixSource ``

## `` PCGAttributePropertySelectorBlueprintHelpers:GetAttributeName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — PCG|PCGAttributePropertySelector.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Selector `` | `` FPCGAttributePropertySelector `` | out, reference, const | — |

`` /Script/PCG.PCGAttributePropertySelectorBlueprintHelpers:GetAttributeName ``

## `` PCGAttributePropertySelectorBlueprintHelpers:GetDomainName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — PCG|PCGAttributePropertySelector.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Selector `` | `` FPCGAttributePropertySelector `` | out, reference, const | — |

`` /Script/PCG.PCGAttributePropertySelectorBlueprintHelpers:GetDomainName ``

## `` PCGAttributePropertySelectorBlueprintHelpers:GetExtraNames ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Категория — PCG|PCGAttributePropertySelector.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Selector `` | `` FPCGAttributePropertySelector `` | out, reference, const | — |

`` /Script/PCG.PCGAttributePropertySelectorBlueprintHelpers:GetExtraNames ``

## `` PCGAttributePropertySelectorBlueprintHelpers:GetExtraProperty ``

В метаданных движка назначение этой функции не описано.

Результат — `` EPCGExtraProperties ``.

Категория — PCG|PCGAttributePropertySelector.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Selector `` | `` FPCGAttributePropertySelector `` | out, reference, const | — |

`` /Script/PCG.PCGAttributePropertySelectorBlueprintHelpers:GetExtraProperty ``

## `` PCGAttributePropertySelectorBlueprintHelpers:GetName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — PCG|PCGAttributePropertySelector.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Selector `` | `` FPCGAttributePropertySelector `` | out, reference, const | — |

`` /Script/PCG.PCGAttributePropertySelectorBlueprintHelpers:GetName ``

## `` PCGAttributePropertySelectorBlueprintHelpers:GetPointProperty ``

В метаданных движка назначение этой функции не описано.

Результат — `` EPCGPointProperties ``.

Категория — PCG|PCGAttributePropertySelector.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Selector `` | `` FPCGAttributePropertySelector `` | out, reference, const | — |

`` /Script/PCG.PCGAttributePropertySelectorBlueprintHelpers:GetPointProperty ``

## `` PCGAttributePropertySelectorBlueprintHelpers:GetPropertyName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — PCG|PCGAttributePropertySelector.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Selector `` | `` FPCGAttributePropertySelector `` | out, reference, const | — |

`` /Script/PCG.PCGAttributePropertySelectorBlueprintHelpers:GetPropertyName ``

## `` PCGAttributePropertySelectorBlueprintHelpers:GetSelection ``

В метаданных движка назначение этой функции не описано.

Результат — `` EPCGAttributePropertySelection ``.

Категория — PCG|PCGAttributePropertySelector.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Selector `` | `` FPCGAttributePropertySelector `` | out, reference, const | — |

`` /Script/PCG.PCGAttributePropertySelectorBlueprintHelpers:GetSelection ``

## `` PCGAttributePropertySelectorBlueprintHelpers:SetAttributeName ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|PCGAttributePropertySelector.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Selector `` | `` FPCGAttributePropertySelector `` | out, reference | — |
| `` InAttributeName `` | `` FName `` | — | — |
| `` bResetExtraNames `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGAttributePropertySelectorBlueprintHelpers:SetAttributeName ``

## `` PCGAttributePropertySelectorBlueprintHelpers:SetDomainName ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|PCGAttributePropertySelector.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Selector `` | `` FPCGAttributePropertySelector `` | out, reference | — |
| `` InDomainName `` | `` FName `` | — | — |
| `` bResetExtraNames `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGAttributePropertySelectorBlueprintHelpers:SetDomainName ``

## `` PCGAttributePropertySelectorBlueprintHelpers:SetExtraProperty ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|PCGAttributePropertySelector.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Selector `` | `` FPCGAttributePropertySelector `` | out, reference | — |
| `` InExtraProperty `` | `` EPCGExtraProperties `` | — | — |
| `` bResetExtraNames `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGAttributePropertySelectorBlueprintHelpers:SetExtraProperty ``

## `` PCGAttributePropertySelectorBlueprintHelpers:SetPointProperty ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|PCGAttributePropertySelector.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Selector `` | `` FPCGAttributePropertySelector `` | out, reference | — |
| `` InPointProperty `` | `` EPCGPointProperties `` | — | — |
| `` bResetExtraNames `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGAttributePropertySelectorBlueprintHelpers:SetPointProperty ``

## `` PCGAttributePropertySelectorBlueprintHelpers:SetPropertyName ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|PCGAttributePropertySelector.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Selector `` | `` FPCGAttributePropertySelector `` | out, reference | — |
| `` InPropertyName `` | `` FName `` | — | — |
| `` bResetExtraNames `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGAttributePropertySelectorBlueprintHelpers:SetPropertyName ``

## `` PCGBasePointData:BP_AllocateProperties ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PointData.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Properties `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:BP_AllocateProperties ``

## `` PCGBasePointData:BP_SetPointsFrom ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PointData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InData `` | `` UPCGBasePointData* `` | const | — |
| `` InDataIndices `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:BP_SetPointsFrom ``

## `` PCGBasePointData:GetBoundsMax ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointIndex `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:GetBoundsMax ``

## `` PCGBasePointData:GetBoundsMaxValuesFromRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FVector> ``.

Категория — PointData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputRange `` | `` FPCGPointInputRange `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:GetBoundsMaxValuesFromRange ``

## `` PCGBasePointData:GetBoundsMin ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointIndex `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:GetBoundsMin ``

## `` PCGBasePointData:GetBoundsMinValuesFromRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FVector> ``.

Категория — PointData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputRange `` | `` FPCGPointInputRange `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:GetBoundsMinValuesFromRange ``

## `` PCGBasePointData:GetColor ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector4 ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointIndex `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:GetColor ``

## `` PCGBasePointData:GetColorValuesFromRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FVector4> ``.

Категория — PointData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputRange `` | `` FPCGPointInputRange `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:GetColorValuesFromRange ``

## `` PCGBasePointData:GetDensity ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointIndex `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:GetDensity ``

## `` PCGBasePointData:GetDensityBounds ``

В метаданных движка назначение этой функции не описано.

Результат — `` FBoxSphereBounds ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointIndex `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:GetDensityBounds ``

## `` PCGBasePointData:GetDensityValuesFromRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<float> ``.

Категория — PointData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputRange `` | `` FPCGPointInputRange `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:GetDensityValuesFromRange ``

## `` PCGBasePointData:GetExtents ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointIndex `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:GetExtents ``

## `` PCGBasePointData:GetLocalBounds ``

В метаданных движка назначение этой функции не описано.

Результат — `` FBox ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointIndex `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:GetLocalBounds ``

## `` PCGBasePointData:GetLocalCenter ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointIndex `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:GetLocalCenter ``

## `` PCGBasePointData:GetLocalDensityBounds ``

В метаданных движка назначение этой функции не описано.

Результат — `` FBox ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointIndex `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:GetLocalDensityBounds ``

## `` PCGBasePointData:GetLocalSize ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointIndex `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:GetLocalSize ``

## `` PCGBasePointData:GetMetadataEntry ``

В метаданных движка назначение этой функции не описано.

Результат — `` int64 ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointIndex `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:GetMetadataEntry ``

## `` PCGBasePointData:GetMetadataEntryValuesFromRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<int64> ``.

Категория — PointData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputRange `` | `` FPCGPointInputRange `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:GetMetadataEntryValuesFromRange ``

## `` PCGBasePointData:GetNumPoints ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — PointData.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGBasePointData:GetNumPoints ``

## `` PCGBasePointData:GetPointFromRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` FPCGPoint ``.

Категория — PointData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputRange `` | `` FPCGPointInputRange `` | out, reference, const | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:GetPointFromRange ``

## `` PCGBasePointData:GetScaledExtents ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointIndex `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:GetScaledExtents ``

## `` PCGBasePointData:GetScaledLocalSize ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointIndex `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:GetScaledLocalSize ``

## `` PCGBasePointData:GetSeed ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointIndex `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:GetSeed ``

## `` PCGBasePointData:GetSeedValuesFromRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<int32> ``.

Категория — PointData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputRange `` | `` FPCGPointInputRange `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:GetSeedValuesFromRange ``

## `` PCGBasePointData:GetSteepness ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointIndex `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:GetSteepness ``

## `` PCGBasePointData:GetSteepnessValuesFromRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<float> ``.

Категория — PointData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputRange `` | `` FPCGPointInputRange `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:GetSteepnessValuesFromRange ``

## `` PCGBasePointData:GetTransform ``

В метаданных движка назначение этой функции не описано.

Результат — `` FTransform ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointIndex `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:GetTransform ``

## `` PCGBasePointData:GetTransformValuesFromRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FTransform> ``.

Категория — PointData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputRange `` | `` FPCGPointInputRange `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:GetTransformValuesFromRange ``

## `` PCGBasePointData:IsEmpty ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PointData.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGBasePointData:IsEmpty ``

## `` PCGBasePointData:SetBoundsMax ``

Установить все одинаковые значения максимума границ

Результат — `` void ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoundsMax `` | `` FVector `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:SetBoundsMax ``

## `` PCGBasePointData:SetBoundsMaxValuesOnRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PointData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputRange `` | `` FPCGPointOutputRange `` | out, reference | — |
| `` Values `` | `` TArray<FVector> `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:SetBoundsMaxValuesOnRange ``

## `` PCGBasePointData:SetBoundsMin ``

Установить все одинаковые значения минимума границ

Результат — `` void ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBoundsMin `` | `` FVector `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:SetBoundsMin ``

## `` PCGBasePointData:SetBoundsMinValuesOnRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PointData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputRange `` | `` FPCGPointOutputRange `` | out, reference | — |
| `` Values `` | `` TArray<FVector> `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:SetBoundsMinValuesOnRange ``

## `` PCGBasePointData:SetColor ``

Установить все одинаковые значения цветов

Результат — `` void ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InColor `` | `` FVector4 `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:SetColor ``

## `` PCGBasePointData:SetColorValuesOnRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PointData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputRange `` | `` FPCGPointOutputRange `` | out, reference | — |
| `` Values `` | `` TArray<FVector4> `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:SetColorValuesOnRange ``

## `` PCGBasePointData:SetDensity ``

Установить все одинаковые значения плотности

Результат — `` void ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDensity `` | `` float `` | — | — |

`` /Script/PCG.PCGBasePointData:SetDensity ``

## `` PCGBasePointData:SetDensityValuesOnRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PointData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputRange `` | `` FPCGPointOutputRange `` | out, reference | — |
| `` Values `` | `` TArray<float> `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:SetDensityValuesOnRange ``

## `` PCGBasePointData:SetExtents ``

Установить все одинаковые значения протяжённости

Результат — `` void ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InExtents `` | `` FVector `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:SetExtents ``

## `` PCGBasePointData:SetLocalCenter ``

Установить все одинаковые значения локальных центров

Результат — `` void ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLocalCenter `` | `` FVector `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:SetLocalCenter ``

## `` PCGBasePointData:SetMetadataEntry ``

Установить все одинаковые значения записей метаданных

Результат — `` void ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMetadataEntry `` | `` int64 `` | — | — |

`` /Script/PCG.PCGBasePointData:SetMetadataEntry ``

## `` PCGBasePointData:SetMetadataEntryValuesOnRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PointData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputRange `` | `` FPCGPointOutputRange `` | out, reference | — |
| `` Values `` | `` TArray<int64> `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:SetMetadataEntryValuesOnRange ``

## `` PCGBasePointData:SetNumPoints ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PointData.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNumPoints `` | `` int32 `` | — | — |
| `` bInitializeValues `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGBasePointData:SetNumPoints ``

## `` PCGBasePointData:SetPointOnRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PointData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputRange `` | `` FPCGPointOutputRange `` | out, reference | — |
| `` Index `` | `` int32 `` | — | — |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:SetPointOnRange ``

## `` PCGBasePointData:SetSeed ``

Установить все одинаковые начальные значения

Результат — `` void ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSeed `` | `` int32 `` | — | — |

`` /Script/PCG.PCGBasePointData:SetSeed ``

## `` PCGBasePointData:SetSeedValuesOnRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PointData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputRange `` | `` FPCGPointOutputRange `` | out, reference | — |
| `` Values `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:SetSeedValuesOnRange ``

## `` PCGBasePointData:SetSteepness ``

Установить все одинаковые значения крутизны

Результат — `` void ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSteepness `` | `` float `` | — | — |

`` /Script/PCG.PCGBasePointData:SetSteepness ``

## `` PCGBasePointData:SetSteepnessValuesOnRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PointData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputRange `` | `` FPCGPointOutputRange `` | out, reference | — |
| `` Values `` | `` TArray<float> `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:SetSteepnessValuesOnRange ``

## `` PCGBasePointData:SetTransform ``

Установить все одинаковые значения преобразований

Результат — `` void ``.

Категория — PointData.

Флаги — RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTransform `` | `` FTransform `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:SetTransform ``

## `` PCGBasePointData:SetTransformValuesOnRange ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PointData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutputRange `` | `` FPCGPointOutputRange `` | out, reference | — |
| `` Values `` | `` TArray<FTransform> `` | out, reference, const | — |

`` /Script/PCG.PCGBasePointData:SetTransformValuesOnRange ``

## `` PCGBaseSubgraphSettings:SetSubgraph ``

Используйте этот метод извне для установки подграфа, это необходимо для подключения обратных вызовов редактора

Результат — `` void ``.

Категория — Graph.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGraph `` | `` UPCGGraphInterface* `` | — | — |

`` /Script/PCG.PCGBaseSubgraphSettings:SetSubgraph ``

## `` PCGBlueprintBaseElement:ApplyPreconfiguredSettings ``

Применить предварительно настроенные параметры, заданные в классе по умолчанию. Используется для создания узлов с предварительно заданными настройками. Использовать индекс InPreconfigureInfo, чтобы узнать, какие настройки используются.

Результат — `` void ``.

Категория — PCG|Preconfigure Settings.

Флаги — RequiredAPI, Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPreconfigureInfo `` | `` FPCGPreConfiguredSettingsInfo `` | out, reference, const | — |

`` /Script/PCG.PCGBlueprintBaseElement:ApplyPreconfiguredSettings ``

## `` PCGBlueprintBaseElement:CustomInputLabels ``

Возвращает метки только пользовательских входных контактов

Результат — `` TSet<FName> ``.

Категория — PCG|Input & Output.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGBlueprintBaseElement:CustomInputLabels ``

## `` PCGBlueprintBaseElement:CustomOutputLabels ``

Возвращает метки только пользовательских выходных контактов

Результат — `` TSet<FName> ``.

Категория — PCG|Input & Output.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGBlueprintBaseElement:CustomOutputLabels ``

## `` PCGBlueprintBaseElement:DynamicPinTypesOverride ``

Если в настройках схемы включены "Динамические контакты", переопределите эту функцию, чтобы указать тип данного контакта. Можно использовать GetTypeUnionOfIncidentEdges из настроек, чтобы получить объединение типов входов для данного контакта. Используйте побитовый оператор ИЛИ, чтобы объединить несколько типов.

Результат — `` int32 ``.

Категория — PCG|Node Customization.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` UPCGSettings* `` | const | — |
| `` InPin `` | `` UPCGPin* `` | const | — |

`` /Script/PCG.PCGBlueprintBaseElement:DynamicPinTypesOverride ``

## `` PCGBlueprintBaseElement:Execute ``

Основная функция выполнения, содержащая логику для этого элемента PCG. Используйте GetContextHandle, чтобы получить доступ к контексту.
@param Input — коллекция входных данных, содержащая все данные, передаваемые в узел.
@param Output — коллекция данных, которая будет передана на выход узла, с контактами, соответствующими заданным во время выполнения.

Результат — `` void ``.

Категория — PCG|Execution.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Input `` | `` FPCGDataCollection `` | out, reference, const | — |
| `` Output `` | `` FPCGDataCollection `` | out | — |

`` /Script/PCG.PCGBlueprintBaseElement:Execute ``

## `` PCGBlueprintBaseElement:GetContextHandle ``

В метаданных движка назначение этой функции не описано.

Результат — `` FPCGBlueprintContextHandle ``.

Категория — PCG|Advanced.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGBlueprintBaseElement:GetContextHandle ``

## `` PCGBlueprintBaseElement:GetInputPinByLabel ``

Возвращает true, если имеется входной контакт с соответствующей меткой. Если контакт найден, его свойства копируются в OutFoundPin

Результат — `` bool ``.

Категория — PCG|Input & Output.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinLabel `` | `` FName `` | — | — |
| `` OutFoundPin `` | `` FPCGPinProperties `` | out | — |

`` /Script/PCG.PCGBlueprintBaseElement:GetInputPinByLabel ``

## `` PCGBlueprintBaseElement:GetInputPins ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FPCGPinProperties> ``.

Категория — PCG|Input & Output.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGBlueprintBaseElement:GetInputPins ``

## `` PCGBlueprintBaseElement:GetOutputPinByLabel ``

Возвращает true, если существует выходной контакт с соответствующей меткой. Если контакт найден, его свойства копируются в OutFoundPin

Результат — `` bool ``.

Категория — PCG|Input & Output.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinLabel `` | `` FName `` | — | — |
| `` OutFoundPin `` | `` FPCGPinProperties `` | out | — |

`` /Script/PCG.PCGBlueprintBaseElement:GetOutputPinByLabel ``

## `` PCGBlueprintBaseElement:GetOutputPins ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FPCGPinProperties> ``.

Категория — PCG|Input & Output.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGBlueprintBaseElement:GetOutputPins ``

## `` PCGBlueprintBaseElement:GetRandomStreamWithContext ``

Создаёт случайный поток на основе настроек и исходного компонента

Результат — `` FRandomStream ``.

Категория — PCG|Random.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InContextHandle `` | `` FPCGBlueprintContextHandle `` | out, reference, const | — |

`` /Script/PCG.PCGBlueprintBaseElement:GetRandomStreamWithContext ``

## `` PCGBlueprintBaseElement:GetSeedWithContext ``

Получает начальное значение на основе соответствующих настроек и исходного компонента

Результат — `` int32 ``.

Категория — PCG|Random.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InContextHandle `` | `` FPCGBlueprintContextHandle `` | out, reference, const | — |

`` /Script/PCG.PCGBlueprintBaseElement:GetSeedWithContext ``

## `` PCGBlueprintBaseElement:IsCacheableOverride ``

Переопределить свойство узла IsCacheable, когда оно зависит от настроек вашего узла. Если true, узел будет кэширован; в противном случае будет выполняться всегда.

Результат — `` bool ``.

Категория — PCG|Execution.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent, Const.

`` /Script/PCG.PCGBlueprintBaseElement:IsCacheableOverride ``

## `` PCGBlueprintBaseElement:NodeColorOverride ``

Переопределить цвет узла по умолчанию.

Результат — `` FLinearColor ``.

Категория — PCG|Node Customization.

Флаги — RequiredAPI, Native, Event, Public, HasDefaults, BlueprintEvent, Const.

`` /Script/PCG.PCGBlueprintBaseElement:NodeColorOverride ``

## `` PCGBlueprintBaseElement:NodeTitleOverride ``

Переопределить название узла по умолчанию

Результат — `` FName ``.

Категория — PCG|Node Customization.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent, Const.

`` /Script/PCG.PCGBlueprintBaseElement:NodeTitleOverride ``

## `` PCGBlueprintBaseElement:NodeTypeOverride ``

Переопределить, чтобы изменить тип узла.

Результат — `` EPCGSettingsType ``.

Категория — PCG|Node Customization.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent, Const.

`` /Script/PCG.PCGBlueprintBaseElement:NodeTypeOverride ``

## `` PCGBlueprintElement:ExecuteWithContext ``

Основная функция выполнения, содержащая логику для этого элемента PCG, принимающая контекст в качестве параметра.
@param InContext — контекст выполнения
@param Input — коллекция входных данных, содержащая все данные, передаваемые в узел.
@param Output — коллекция данных, которая будет передана в качестве выходных данных узла, с контактами, соответствующими предоставленным при выполнении.

Результат — `` void ``.

Категория — PCG|Execution.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InContext `` | `` FPCGContext `` | out, reference | — |
| `` Input `` | `` FPCGDataCollection `` | out, reference, const | — |
| `` Output `` | `` FPCGDataCollection `` | out | — |

`` /Script/PCG.PCGBlueprintElement:ExecuteWithContext ``

## `` PCGBlueprintElement:GetContext ``

Извлекает контекст выполнения; обратите внимание, что это недопустимо за пределами действия функций выполнения

Результат — `` FPCGContext ``.

Категория — PCG|Advanced.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGBlueprintElement:GetContext ``

## `` PCGBlueprintElement:GetRandomStream ``

Создаёт случайный поток на основе настроек и исходного компонента

Результат — `` FRandomStream ``.

Категория — PCG|Random.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InContext `` | `` FPCGContext `` | out, reference | — |

`` /Script/PCG.PCGBlueprintElement:GetRandomStream ``

## `` PCGBlueprintElement:GetSeed ``

Получает начальное значение на основе соответствующих настроек и исходного компонента

Результат — `` int32 ``.

Категория — PCG|Random.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InContext `` | `` FPCGContext `` | out, reference | — |

`` /Script/PCG.PCGBlueprintElement:GetSeed ``

## `` PCGBlueprintElement:IterationLoop ``

Вызывает IterationLoopBody фиксированное количество раз, дополнительные параметры используются для возможной инициализации выходных данных, но в остальном используются для устранения необходимости поддерживать переменные

Результат — `` void ``.

Категория — PCG|Flow Control.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InContext `` | `` FPCGContext `` | out, reference | — |
| `` NumIterations `` | `` int64 `` | — | — |
| `` OutData `` | `` UPCGPointData* `` | out | — |
| `` OptionalA `` | `` UPCGSpatialData* `` | const | `` None `` |
| `` OptionalB `` | `` UPCGSpatialData* `` | const | `` None `` |
| `` OptionalOutData `` | `` UPCGPointData* `` | — | `` None `` |
| `` bGameThread `` | `` bool `` | — | `` false `` |

`` /Script/PCG.PCGBlueprintElement:IterationLoop ``

## `` PCGBlueprintElement:IterationLoopBody ``

Многопоточный цикл, который будет вызываться N раз (определяется параметром итерационного цикла NumIterations).
Все точки будут добавлены по порядку (в конечном массиве итерация 0 будет стоять перед итерацией 1).
@param InContext   - Контекст выполнения
@param Iteration   - Индекс текущей итерации. Должен использоваться только для доступа к входным данным, так как это многопоточный вызов. Обращаться к выходным данным небезопасно.
@param InA         - Необязательные входные пространственные данные, допустимо значение null. Константа, нельзя менять.
@param InB         - Необязательные входные пространственные данные, допустимо значение null. Константа, нельзя менять.
@param OutPoint    - Точка, которая будет добавлена ​​к выходным данным. Можно изменить.
@param OutMetadata - Выходные метаданные, в которые записывается атрибут. Можно изменить.
@returns Принимает значение true, если точку следует сохранить, false — если нет.

Результат — `` bool ``.

Категория — PCG|Flow Control.

Флаги — RequiredAPI, Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InContext `` | `` FPCGContext `` | out, reference, const | — |
| `` Iteration `` | `` int64 `` | — | — |
| `` InA `` | `` UPCGSpatialData* `` | const | — |
| `` InB `` | `` UPCGSpatialData* `` | const | — |
| `` OutPoint `` | `` FPCGPoint `` | out | — |
| `` OutMetadata `` | `` UPCGMetadata* `` | — | — |

`` /Script/PCG.PCGBlueprintElement:IterationLoopBody ``

## `` PCGBlueprintElement:NestedLoop ``

Вызывает функцию NestedLoopBody для всех пар вложенных циклов (например, (o, i) для всех "o" во внешних циклах и "i" во внутренних)

Результат — `` void ``.

Категория — PCG|FLow Control.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InContext `` | `` FPCGContext `` | out, reference | — |
| `` InOuterData `` | `` UPCGPointData* `` | const | — |
| `` InInnerData `` | `` UPCGPointData* `` | const | — |
| `` OutData `` | `` UPCGPointData* `` | out | — |
| `` OptionalOutData `` | `` UPCGPointData* `` | — | `` None `` |
| `` bGameThread `` | `` bool `` | — | `` false `` |

`` /Script/PCG.PCGBlueprintElement:NestedLoop ``

## `` PCGBlueprintElement:NestedLoopBody ``

Многопоточный цикл, который будет повторяться по всем парам вложенных циклов (например, (o, i) для всех "o" во внешних циклах и "i" во внутренних).
Все точки будут добавлены в том же порядке, что и во входе (например: (0,0), (0,1), (0,2), ...). Будет вызываться функцией вложенного цикла.
@param InContext      - Контекст выполнения
@param InOuterData    - Данные внешней точки. Постоянная величина, не менять.
@param InInnerData    - Данные внутренней точки. Постоянная величина, не менять.
@param InOuterPoint   - Внешняя точка для текущего повторения. Постоянная величина, не менять.
@param InInnerPoint   - Внутренняя точка для текущего повторения. Постоянная величина, не менять.
@param OutPoint       - Точка, которая будет добавлена ​​к выходным данным. Можно изменить.
@param OutMetadata    - Выходные метаданные, в которые записывается атрибут. Можно изменить.
@param OuterIteration - Индекс текущей точки во внешних данных. Должен использоваться только для доступа к входным данным, так как это многопоточный вызов. Обращаться к выходным данным небезопасно.
@param InnerIteration - Индекс текущей точки во внутренних данных. Должен использоваться только для доступа к входным данным, так как это многопоточный вызов. Обращаться к выходным данным небезопасно.
@returns Принимает значение true, если точку следует сохранить, false — если нет.

Результат — `` bool ``.

Категория — PCG|Flow Control.

Флаги — RequiredAPI, Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InContext `` | `` FPCGContext `` | out, reference, const | — |
| `` InOuterData `` | `` UPCGPointData* `` | const | — |
| `` InInnerData `` | `` UPCGPointData* `` | const | — |
| `` InOuterPoint `` | `` FPCGPoint `` | out, reference, const | — |
| `` InInnerPoint `` | `` FPCGPoint `` | out, reference, const | — |
| `` OutPoint `` | `` FPCGPoint `` | out | — |
| `` OutMetadata `` | `` UPCGMetadata* `` | — | — |
| `` OuterIteration `` | `` int64 `` | — | — |
| `` InnerIteration `` | `` int64 `` | — | — |

`` /Script/PCG.PCGBlueprintElement:NestedLoopBody ``

## `` PCGBlueprintElement:PointLoop ``

Вызывает функцию PointLoopBody во всех точках

Результат — `` void ``.

Категория — PCG|Flow Control.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InContext `` | `` FPCGContext `` | out, reference | — |
| `` InData `` | `` UPCGPointData* `` | const | — |
| `` OutData `` | `` UPCGPointData* `` | out | — |
| `` OptionalOutData `` | `` UPCGPointData* `` | — | `` None `` |
| `` bGameThread `` | `` bool `` | — | `` false `` |

`` /Script/PCG.PCGBlueprintElement:PointLoop ``

## `` PCGBlueprintElement:PointLoopBody ``

Многопоточный цикл, повторяемый для всех точек в InData. Все точки будут добавляться в том же порядке, что и на входе. Будет вызываться функцией цикла точки.
@param InContext   - Контекст выполнения
@param InData      - Данные точки ввода. Постоянная величина, не менять.
@param InPoint     - Точка текущей итерации. Постоянная величина, не менять.
@param OutPoint    - Точка, которая будет добавлена ​​к выходным данным. Можно изменить.
@param OutMetadata - Выходные метаданные, в которые записывается атрибут. Можно изменить.
@param Iteration   - Индекс текущей точки. Должен использоваться только для доступа к входным данным, так как это многопоточный вызов. Обращаться к выходным данным небезопасно.
@returns Принимает значение true, если точку следует сохранить, false — если нет.

Результат — `` bool ``.

Категория — PCG|Flow Control.

Флаги — RequiredAPI, Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InContext `` | `` FPCGContext `` | out, reference, const | — |
| `` InData `` | `` UPCGPointData* `` | const | — |
| `` InPoint `` | `` FPCGPoint `` | out, reference, const | — |
| `` OutPoint `` | `` FPCGPoint `` | out | — |
| `` OutMetadata `` | `` UPCGMetadata* `` | — | — |
| `` Iteration `` | `` int64 `` | — | — |

`` /Script/PCG.PCGBlueprintElement:PointLoopBody ``

## `` PCGBlueprintElement:VariableLoop ``

Вызывает функцию VariableLoopBody на всех точках; каждый вызов может возвращать переменное количество точек

Результат — `` void ``.

Категория — PCG|Flow Control.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InContext `` | `` FPCGContext `` | out, reference | — |
| `` InData `` | `` UPCGPointData* `` | const | — |
| `` OutData `` | `` UPCGPointData* `` | out | — |
| `` OptionalOutData `` | `` UPCGPointData* `` | — | `` None `` |
| `` bGameThread `` | `` bool `` | — | `` false `` |

`` /Script/PCG.PCGBlueprintElement:VariableLoop ``

## `` PCGBlueprintElement:VariableLoopBody ``

Многопоточный цикл, вызываемый для всех точек в InData. Может возвращать переменное количество точек вывода.
Все точки будут добавляться в том же порядке, что и на входе. Вызывается функцией переменного цикла.
@param InContext   - Контекст выполнения
@param InData      - Данные точки ввода. Константа, нельзя менять.
@param InPoint     - Точка текущей итерации. Константа, нельзя менять.
@param OutMetadata - Выходные метаданные, в которые записывается атрибут. Можно изменить.
@param Iteration   - Индекс текущей точки. Должен использоваться только для доступа к входным данным, так как это многопоточный вызов. Обращаться к выходным данным небезопасно.
@returns Массив новых точек, который будет добавлен к данным точки вывода.

Результат — `` TArray<FPCGPoint> ``.

Категория — PCG|Flow Control.

Флаги — RequiredAPI, Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InContext `` | `` FPCGContext `` | out, reference, const | — |
| `` InData `` | `` UPCGPointData* `` | const | — |
| `` InPoint `` | `` FPCGPoint `` | out, reference, const | — |
| `` OutMetadata `` | `` UPCGMetadata* `` | — | — |
| `` Iteration `` | `` int64 `` | — | — |

`` /Script/PCG.PCGBlueprintElement:VariableLoopBody ``

## `` PCGBlueprintHelpers:ComputeSeedFromPosition ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — PCG|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPosition `` | `` FVector `` | out, reference, const | — |

`` /Script/PCG.PCGBlueprintHelpers:ComputeSeedFromPosition ``

## `` PCGBlueprintHelpers:CreatePCGDataFromActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGData* ``.

Категория — PCG|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InActor `` | `` AActor* `` | — | — |
| `` bParseActor `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGBlueprintHelpers:CreatePCGDataFromActor ``

## `` PCGBlueprintHelpers:DuplicateData ``

Желательно использовать DuplicateDataWithContext

Результат — `` UPCGData* ``.

Категория — PCG|Temporary.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InData `` | `` UPCGData* `` | const | — |
| `` Context `` | `` FPCGContext `` | out, reference | — |
| `` bInitializeMetadata `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGBlueprintHelpers:DuplicateData ``

## `` PCGBlueprintHelpers:DuplicateDataWithContext ``

Возвращает копию данных с наследованием метаданных пространственных данных.

Результат — `` UPCGData* ``.

Категория — PCG|Data.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InData `` | `` UPCGData* `` | const | — |
| `` ContextHandle `` | `` FPCGBlueprintContextHandle `` | out, reference, const | — |
| `` bInitializeMetadata `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGBlueprintHelpers:DuplicateDataWithContext ``

## `` PCGBlueprintHelpers:ExtractStructureAsAttributeSet ``

Извлечь заданное свойство из структуры в набор атрибутов. Если свойство имеет значение None, будет извлечена вся структура. Работает только со структурой в качестве ввода.
@param Struct Структура для извлечения
@param PropertyPath Путь к свойству в структуре для извлечения. Должно быть допустимое свойство. Если значение None, будет извлечена структура как входные данные.
@param OutputAttributeName Если извлекаемое свойство не является структурой/объектом, можно предоставить переопределение названия выходного атрибута. Использовать @Source для использования PropertyName.
@param bExtract Если путь к свойству не равен None и ссылается на объект/структуру, предоставить возможность извлечь все его элементы за один раз.
@param bStrictlySanitizeNames Название выходного атрибута по умолчанию уже очищено, но оно сохраняет некоторые символы, например пробелы.
Это более строгий вариант: если имя не соответствует правилу именования объектов (в основном только буквенно-цифровые символы и «_»), оно будет очищено.
Необходимо, если есть случаи с пробелами, которые несовместимы с атрибутами PCG.
@return Извлечённые данные параметра. Может быть null, если что-то пошло не так.

Результат — `` UPCGParamData* ``.

Категория — PCG|Data.

Флаги — Final, RequiredAPI, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Struct `` | `` int32 `` | out, reference, const | — |
| `` PropertyPath `` | `` FName `` | const | `` None `` |
| `` OutputAttributeName `` | `` FName `` | const | `` @Source `` |
| `` bExtract `` | `` bool `` | const | `` true `` |
| `` bStrictlySanitizeNames `` | `` bool `` | const | `` true `` |

`` /Script/PCG.PCGBlueprintHelpers:ExtractStructureAsAttributeSet ``

## `` PCGBlueprintHelpers:FlushPCGCache ``

Очистить кэш для использования любых элементов, от которых зависит PCG в среде выполнения. Аналогично команде `pcg.FlushCache`. Если успешно, возвращает true.

Результат — `` bool ``.

Категория — PCG.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/PCG.PCGBlueprintHelpers:FlushPCGCache ``

## `` PCGBlueprintHelpers:GetActorBoundsPCG ``

В метаданных движка назначение этой функции не описано.

Результат — `` FBox ``.

Категория — PCG|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InActor `` | `` AActor* `` | — | — |
| `` bIgnorePCGCreatedComponents `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGBlueprintHelpers:GetActorBoundsPCG ``

## `` PCGBlueprintHelpers:GetActorData ``

Желательно использовать GetActorDataWithContext

Результат — `` UPCGData* ``.

Категория — PCG|Temporary.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FPCGContext `` | out, reference | — |

`` /Script/PCG.PCGBlueprintHelpers:GetActorData ``

## `` PCGBlueprintHelpers:GetActorDataWithContext ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGData* ``.

Категория — PCG|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ContextHandle `` | `` FPCGBlueprintContextHandle `` | out, reference, const | — |

`` /Script/PCG.PCGBlueprintHelpers:GetActorDataWithContext ``

## `` PCGBlueprintHelpers:GetActorLocalBoundsPCG ``

В метаданных движка назначение этой функции не описано.

Результат — `` FBox ``.

Категория — PCG|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InActor `` | `` AActor* `` | — | — |
| `` bIgnorePCGCreatedComponents `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGBlueprintHelpers:GetActorLocalBoundsPCG ``

## `` PCGBlueprintHelpers:GetComponent ``

Желательно использовать GetComponentWithContext

Результат — `` UPCGComponent* ``.

Категория — PCG|Temporary.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FPCGContext `` | out, reference | — |

`` /Script/PCG.PCGBlueprintHelpers:GetComponent ``

## `` PCGBlueprintHelpers:GetComponentWithContext ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGComponent* ``.

Категория — PCG|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ContextHandle `` | `` FPCGBlueprintContextHandle `` | out, reference, const | — |

`` /Script/PCG.PCGBlueprintHelpers:GetComponentWithContext ``

## `` PCGBlueprintHelpers:GetExtents ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — PCG|Points.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPoint `` | `` FPCGPoint `` | out, reference, const | — |

`` /Script/PCG.PCGBlueprintHelpers:GetExtents ``

## `` PCGBlueprintHelpers:GetInputData ``

Желательно использовать GetInputDataWithContext

Результат — `` UPCGData* ``.

Категория — PCG|Temporary.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FPCGContext `` | out, reference | — |

`` /Script/PCG.PCGBlueprintHelpers:GetInputData ``

## `` PCGBlueprintHelpers:GetInputDataWithContext ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGData* ``.

Категория — PCG|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ContextHandle `` | `` FPCGBlueprintContextHandle `` | out, reference, const | — |

`` /Script/PCG.PCGBlueprintHelpers:GetInputDataWithContext ``

## `` PCGBlueprintHelpers:GetInterpolatedPCGLandscapeLayerWeights ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FPCGLandscapeLayerWeight> ``.

Категория — PCG|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` Location `` | `` FVector `` | out, reference, const | — |

`` /Script/PCG.PCGBlueprintHelpers:GetInterpolatedPCGLandscapeLayerWeights ``

## `` PCGBlueprintHelpers:GetLocalCenter ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — PCG|Points.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPoint `` | `` FPCGPoint `` | out, reference, const | — |

`` /Script/PCG.PCGBlueprintHelpers:GetLocalCenter ``

## `` PCGBlueprintHelpers:GetOriginalComponent ``

Желательно использовать GetOriginalComponentWithContext

Результат — `` UPCGComponent* ``.

Категория — PCG|Temporary.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FPCGContext `` | out, reference | — |

`` /Script/PCG.PCGBlueprintHelpers:GetOriginalComponent ``

## `` PCGBlueprintHelpers:GetOriginalComponentWithContext ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGComponent* ``.

Категория — PCG|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ContextHandle `` | `` FPCGBlueprintContextHandle `` | out, reference, const | — |

`` /Script/PCG.PCGBlueprintHelpers:GetOriginalComponentWithContext ``

## `` PCGBlueprintHelpers:GetRandomStreamFromPoint ``

Создаёт случайный поток из начального значения точки и начального значения компонента или настроек (необязательно)

Результат — `` FRandomStream ``.

Категория — PCG|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPoint `` | `` FPCGPoint `` | out, reference, const | — |
| `` OptionalSettings `` | `` UPCGSettings* `` | const | `` None `` |
| `` OptionalComponent `` | `` UPCGComponent* `` | const | `` None `` |

`` /Script/PCG.PCGBlueprintHelpers:GetRandomStreamFromPoint ``

## `` PCGBlueprintHelpers:GetRandomStreamFromTwoPoints ``

Создаёт случайный поток, используя случайные начальные значения из двух точек, а также начальные значения компонента или настроек (необязательно)

Результат — `` FRandomStream ``.

Категория — PCG|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointA `` | `` FPCGPoint `` | out, reference, const | — |
| `` InPointB `` | `` FPCGPoint `` | out, reference, const | — |
| `` OptionalSettings `` | `` UPCGSettings* `` | const | `` None `` |
| `` OptionalComponent `` | `` UPCGComponent* `` | const | `` None `` |

`` /Script/PCG.PCGBlueprintHelpers:GetRandomStreamFromTwoPoints ``

## `` PCGBlueprintHelpers:GetSettings ``

Желательно использовать GetSettingsWithContext

Результат — `` UPCGSettings* ``.

Категория — PCG|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FPCGContext `` | out, reference | — |

`` /Script/PCG.PCGBlueprintHelpers:GetSettings ``

## `` PCGBlueprintHelpers:GetSettingsWithContext ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGSettings* ``.

Категория — PCG|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ContextHandle `` | `` FPCGBlueprintContextHandle `` | out, reference, const | — |

`` /Script/PCG.PCGBlueprintHelpers:GetSettingsWithContext ``

## `` PCGBlueprintHelpers:GetTargetActor ``

Желательно использовать GetTargetActorWithContext

Результат — `` AActor* ``.

Категория — PCG|Temporary.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FPCGContext `` | out, reference | — |
| `` SpatialData `` | `` UPCGSpatialData* `` | — | — |

`` /Script/PCG.PCGBlueprintHelpers:GetTargetActor ``

## `` PCGBlueprintHelpers:GetTargetActorWithContext ``

В метаданных движка назначение этой функции не описано.

Результат — `` AActor* ``.

Категория — PCG|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ContextHandle `` | `` FPCGBlueprintContextHandle `` | out, reference, const | — |
| `` SpatialData `` | `` UPCGSpatialData* `` | — | — |

`` /Script/PCG.PCGBlueprintHelpers:GetTargetActorWithContext ``

## `` PCGBlueprintHelpers:GetTaskId ``

Желательно использовать GetTaskIdWithContext

Результат — `` int64 ``.

Категория — PCG|Temporary.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FPCGContext `` | out, reference | — |

`` /Script/PCG.PCGBlueprintHelpers:GetTaskId ``

## `` PCGBlueprintHelpers:GetTaskIdWithContext ``

В метаданных движка назначение этой функции не описано.

Результат — `` int64 ``.

Категория — PCG|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ContextHandle `` | `` FPCGBlueprintContextHandle `` | out, reference, const | — |

`` /Script/PCG.PCGBlueprintHelpers:GetTaskIdWithContext ``

## `` PCGBlueprintHelpers:GetTransformedBounds ``

В метаданных движка назначение этой функции не описано.

Результат — `` FBox ``.

Категория — PCG|Points.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPoint `` | `` FPCGPoint `` | out, reference, const | — |

`` /Script/PCG.PCGBlueprintHelpers:GetTransformedBounds ``

## `` PCGBlueprintHelpers:RefreshPCGRuntimeComponent ``

Обновить компонент, заданный для генерирования в среде выполнения, если какие-то параметры изменены. Также может очищать кэш.

Результат — `` void ``.

Категория — PCG|Runtime.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InComponent `` | `` UPCGComponent* `` | — | — |
| `` bFlushCache `` | `` bool `` | const | `` false `` |

`` /Script/PCG.PCGBlueprintHelpers:RefreshPCGRuntimeComponent ``

## `` PCGBlueprintHelpers:SetExtents ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Points.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPoint `` | `` FPCGPoint `` | out, reference | — |
| `` InExtents `` | `` FVector `` | out, reference, const | — |

`` /Script/PCG.PCGBlueprintHelpers:SetExtents ``

## `` PCGBlueprintHelpers:SetLocalCenter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Points.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPoint `` | `` FPCGPoint `` | out, reference | — |
| `` InLocalCenter `` | `` FVector `` | out, reference, const | — |

`` /Script/PCG.PCGBlueprintHelpers:SetLocalCenter ``

## `` PCGBlueprintHelpers:SetSeedFromPosition ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPoint `` | `` FPCGPoint `` | out, reference | — |

`` /Script/PCG.PCGBlueprintHelpers:SetSeedFromPosition ``

## `` PCGBlueprintPinHelpers:BreakPinProperty ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Pins.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PinProperty `` | `` FPCGPinProperties `` | out, reference, const | — |
| `` Label `` | `` FName `` | out | — |
| `` bAllowMultipleData `` | `` bool `` | out | — |
| `` bAllowMultipleConnections `` | `` bool `` | out | — |
| `` bIsAdvancedPin `` | `` bool `` | out | — |
| `` AllowedType `` | `` EPCGExclusiveDataType `` | out | — |

`` /Script/PCG.PCGBlueprintPinHelpers:BreakPinProperty ``

## `` PCGBlueprintPinHelpers:GetCorrespondingDataType ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — PCG|Pins.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InExclusiveDataType `` | `` EPCGExclusiveDataType `` | — | — |

`` /Script/PCG.PCGBlueprintPinHelpers:GetCorrespondingDataType ``

## `` PCGBlueprintPinHelpers:IsExactlySameType ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|Pins.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AllowedTypes `` | `` int32 `` | — | — |
| `` TypeToCheck `` | `` EPCGExclusiveDataType `` | — | — |

`` /Script/PCG.PCGBlueprintPinHelpers:IsExactlySameType ``

## `` PCGBlueprintPinHelpers:IsOfType ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|Pins.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AllowedTypes `` | `` int32 `` | — | — |
| `` TypeToCheck `` | `` EPCGExclusiveDataType `` | — | — |

`` /Script/PCG.PCGBlueprintPinHelpers:IsOfType ``

## `` PCGBlueprintPinHelpers:MakePinProperty ``

В метаданных движка назначение этой функции не описано.

Результат — `` FPCGPinProperties ``.

Категория — PCG|Pins.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Label `` | `` FName `` | — | — |
| `` bAllowMultipleData `` | `` bool `` | — | — |
| `` bAllowMultipleConnections `` | `` bool `` | — | — |
| `` bIsAdvancedPin `` | `` bool `` | — | — |
| `` AllowedType `` | `` EPCGExclusiveDataType `` | — | `` Any `` |

`` /Script/PCG.PCGBlueprintPinHelpers:MakePinProperty ``

## `` PCGBlueprintPointProcessorElement:IterationLoop ``

Вызывает инициализацию циклов итерации один раз, а итерацию тела цикла — фиксированное количество раз.
@param NumIteration          Количество итераций.
@param InputPointDataA       Необязательные входные данные точек, допустимо значение null. Константа, нельзя менять.
@param InputPointDataB       Необязательные входные данные, допустимо значение null. Константа, нельзя менять.
@param OutputPointData       Выходные данные точек цикла итерации. Можно изменить.
@param bGameThread           Если true, цикл запустится с одиночным потоком в игровом потоке.

Результат — `` void ``.

Категория — PCG|Flow Control.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumIterations `` | `` int32 `` | — | — |
| `` InputPointDataA `` | `` UPCGBasePointData* `` | const | — |
| `` InputPointDataB `` | `` UPCGBasePointData* `` | const | — |
| `` OutputPointData `` | `` UPCGBasePointData* `` | out | — |
| `` bGameThread `` | `` bool `` | — | `` false `` |

`` /Script/PCG.PCGBlueprintPointProcessorElement:IterationLoop ``

## `` PCGBlueprintPointProcessorElement:IterationLoopBody ``

Многопоточный цикл, основанный на диапазоне, который будет вызываться несколько раз.
Использовать OutputRange.RangeSize, чтобы получить количество итераций для обработки в IterationLoopBody [IterationIndex, IterationIndex + OutputRange.RangeSize [

@param IterationIndex        Текущий индекс IterationLoopBody.
@param InputRangeA           Необязательные данные входного диапазона на случай вызова IterationLoop с допустимыми данными InputPointDataA.
@param InputRangeB           Необязательные данные входного диапазона на случай вызова IterationLoop с допустимыми данными InputPointDataB.
@param OutputRange           Данные выходного диапазона IterationLoop, используемые для записи в выходные данные точек.

Результат — `` int32 ``.

Категория — PCG|Flow Control.

Флаги — Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` IterationIndex `` | `` int32 `` | — | — |
| `` InputRangeA `` | `` FPCGPointInputRange `` | out, reference, const | — |
| `` InputRangeB `` | `` FPCGPointInputRange `` | out, reference, const | — |
| `` OutputRange `` | `` FPCGPointOutputRange `` | out, reference | — |

`` /Script/PCG.PCGBlueprintPointProcessorElement:IterationLoopBody ``

## `` PCGBlueprintPointProcessorElement:IterationLoopInitialize ``

Инициализация выходных данных точек IterationLoop. Вызывается один раз перед вызовом IterationLoopBody.
Исходная реализация по умолчанию не наследует пространственные данные, а наследует метаданные из своего первого ввода без значения null, если он существует.

@param NumIteration          Количество итераций.
@param InputPointDataA       Необязательные входные данные точек, допустимо значение null. Константа, нельзя менять.
@param InputPointDataB       Необязательные входные данные, допустимо значение null. Константа, нельзя менять.
@param OutputPointData       Выходные данные точек IterationLoop для инициализации. Можно изменить.

Результат — `` void ``.

Категория — PCG|Flow Control.

Флаги — Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumIterations `` | `` int32 `` | — | — |
| `` InputPointDataA `` | `` UPCGBasePointData* `` | const | — |
| `` InputPointDataB `` | `` UPCGBasePointData* `` | const | — |
| `` OutputPointData `` | `` UPCGBasePointData* `` | — | — |

`` /Script/PCG.PCGBlueprintPointProcessorElement:IterationLoopInitialize ``

## `` PCGBlueprintPointProcessorElement:PointLoop ``

Вызывает PointLoopInitialize один раз, а PointLoopBody — фиксированное количество раз.
@param InputPointData        Входные данные точки. Константа, нельзя менять.
@param OutputPointData       Выходные данные точки PointLoop. Можно изменить.
@param bGameThread           Если true, цикл запустится с одиночным потоком в игровом потоке.

Результат — `` void ``.

Категория — PCG|Flow Control.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputPointData `` | `` UPCGBasePointData* `` | const | — |
| `` OutputPointData `` | `` UPCGBasePointData* `` | out | — |
| `` bGameThread `` | `` bool `` | — | `` false `` |

`` /Script/PCG.PCGBlueprintPointProcessorElement:PointLoop ``

## `` PCGBlueprintPointProcessorElement:PointLoopBody ``

Многопоточный цикл, основанный на диапазоне, который будет вызываться несколько раз.

@param InputRange            Данные входного диапазона, созданные из InputPointData.
@param OutputRange           Данные выходного диапазона PointLoop, используемые для записи в выходные данные точек.

Результат — `` int32 ``.

Категория — PCG|Flow Control.

Флаги — Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputRange `` | `` FPCGPointInputRange `` | out, reference, const | — |
| `` OutputRange `` | `` FPCGPointOutputRange `` | out, reference | — |

`` /Script/PCG.PCGBlueprintPointProcessorElement:PointLoopBody ``

## `` PCGBlueprintPointProcessorElement:PointLoopInitialize ``

Инициализация выходных данных точек PointLoop. Вызывается один раз перед вызовом PointLoopBody.
Исходная реализация по умолчанию наследует пространственные данные и метаданные из ввода.

@param InputPointData        Входные данные точки. Константа, нельзя менять.
@param OutputPointData       Выходные данные точки PointLoop. Можно изменить.

Результат — `` void ``.

Категория — PCG|Flow Control.

Флаги — Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputPointData `` | `` UPCGBasePointData* `` | const | — |
| `` OutputPointData `` | `` UPCGBasePointData* `` | — | — |

`` /Script/PCG.PCGBlueprintPointProcessorElement:PointLoopInitialize ``

## `` PCGBlueprintPointProcessorSimpleElement:Initialize ``

Разрешает выполнять инициализацию данных точки вывода до вызова тела цикла. Вызывается один раз на каждую пару ввод контакта - вывод контакта.

Результат — `` void ``.

Категория — PCG|Flow Control.

Флаги — Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputPointData `` | `` UPCGBasePointData* `` | const | — |
| `` OutputPointData `` | `` UPCGBasePointData* `` | — | — |

`` /Script/PCG.PCGBlueprintPointProcessorSimpleElement:Initialize ``

## `` PCGBlueprintPointProcessorSimpleElement:PointLoopBody ``

Многопоточный цикл, повторяемый для всех точек в InPointData. Все точки будут добавляться в том же порядке, что и на входе.
@param InPointData  - Данные входной точки. Константа, нельзя менять.
@param InPoint     - Точка текущей итерации. Константа, нельзя менять.
@param OutPointData - Данные выходной точки. Можно изменить.
@param OutPoint    - Точка, которая будет добавлена к выходным данным. Можно изменить.
@param PointIndex   - Индекс текущей точки. Должен использоваться только для доступа к входным данным, так как это многопоточный вызов. Обращаться к выходным данным небезопасно.
@returns Возвращает значение true, если точку следует сохранить, false — если нет.

Результат — `` bool ``.

Категория — PCG|Flow Control.

Флаги — Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointData `` | `` UPCGBasePointData* `` | const | — |
| `` InPoint `` | `` FPCGPoint `` | out, reference, const | — |
| `` OutPointData `` | `` UPCGBasePointData* `` | — | — |
| `` OutPoint `` | `` FPCGPoint `` | out | — |
| `` PointIndex `` | `` int64 `` | — | — |

`` /Script/PCG.PCGBlueprintPointProcessorSimpleElement:PointLoopBody ``

## `` PCGBlueprintPointProcessorSimpleElement:RangePointLoopBody ``

Многопоточный цикл, повторяемый для всех точек. Все точки будут добавляться в том же порядке, что и на входе.
Каждый вызов работает с поднабором данных (диапазоны).
@param InputRange  - диапазон ввода. Константа, нельзя менять. Может использоваться для получения диапазонов значений свойства для данных точки ввода.
@param OutputRange - диапазон вывода. Можно изменить. Может использоваться для установки диапазонов значений свойства для данных точки вывода.
@returns Возвращает количество записанных точек.

Результат — `` int32 ``.

Категория — PCG|Flow Control.

Флаги — Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputRange `` | `` FPCGPointInputRange `` | out, reference, const | — |
| `` OutputRange `` | `` FPCGPointOutputRange `` | out, reference | — |

`` /Script/PCG.PCGBlueprintPointProcessorSimpleElement:RangePointLoopBody ``

## `` PCGBlueprintSettings:GetElementType ``

В метаданных движка назначение этой функции не описано.

Результат — `` TSubclassOf<UPCGBlueprintBaseElement> ``.

Категория — Settings|Template.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGBlueprintSettings:GetElementType ``

## `` PCGBlueprintSettings:SetBlueprintElementType ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Settings|Template.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementType `` | `` TSubclassOf<UPCGBlueprintBaseElement> `` | — | — |
| `` ElementInstance `` | `` UPCGBlueprintBaseElement* `` | out | — |

`` /Script/PCG.PCGBlueprintSettings:SetBlueprintElementType ``

## `` PCGBlueprintSettings:SetElementType ``

Не поддерживается: вместо этого используйте SetBlueprintElementType.

Результат — `` void ``.

Категория — Settings|Template.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementType `` | `` TSubclassOf<UPCGBlueprintElement> `` | — | — |
| `` ElementInstance `` | `` UPCGBlueprintElement* `` | out | — |

`` /Script/PCG.PCGBlueprintSettings:SetElementType ``

## `` PCGComponent:AddActorsToManagedResources ``

Создает источник управляемых актеров и добавляет его в текущий компонент. Примечание: предусмотрите в нативном коде использование явного создания, особенно если речь идет о специальных исходных объектах.

Результат — `` void ``.

Категория — PCG.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InActors `` | `` TArray<AActor*> `` | out, reference, const | — |

`` /Script/PCG.PCGComponent:AddActorsToManagedResources ``

## `` PCGComponent:AddComponentsToManagedResources ``

Создает источник управляемых компонентов и добавляет его в текущий компонент. Примечание: предусмотрите в нативном коде использование явного создания, особенно если речь идет о специальных исходных объектах.

Результат — `` void ``.

Категория — PCG.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InComponents `` | `` TArray<UActorComponent*> `` | out, reference, const | — |

`` /Script/PCG.PCGComponent:AddComponentsToManagedResources ``

## `` PCGComponent:AddToManagedResources ``

Регистрирует управляемый ресурс в текущем компоненте

Результат — `` void ``.

Категория — PCG.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InResource `` | `` UPCGManagedResource* `` | — | — |

`` /Script/PCG.PCGComponent:AddToManagedResources ``

## `` PCGComponent:Cleanup ``

Сетевой вызов очистки

Результат — `` void ``.

Категория — PCG.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, NetMulticast, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bRemoveComponents `` | `` bool `` | — | — |

`` /Script/PCG.PCGComponent:Cleanup ``

## `` PCGComponent:CleanupLocal ``

Очищает генерацию с локальной (не удалённой) точки зрения. Не копируется. Применяется задержка.

Результат — `` void ``.

Категория — PCG.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bRemoveComponents `` | `` bool `` | — | — |

`` /Script/PCG.PCGComponent:CleanupLocal ``

## `` PCGComponent:ClearPCGLink ``

Переместить все сгенерированные ресурсы под новый актор по шаблону с очисткой всех ссылок на этот компонент PCG. Возвращает только что созданный актор.

Результат — `` AActor* ``.

Категория — PCG.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TemplateActor `` | `` UClass* `` | — | `` None `` |

`` /Script/PCG.PCGComponent:ClearPCGLink ``

## `` PCGComponent:Generate ``

Вызов сетевой генерации, который также активирует компонент по мере необходимости

Результат — `` void ``.

Категория — PCG.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, NetMulticast, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bForce `` | `` bool `` | — | — |

`` /Script/PCG.PCGComponent:Generate ``

## `` PCGComponent:GenerateLocal ``

Начинает генерацию с локальной (не удалённой) точки зрения. Не копируется. Применяется задержка.

Результат — `` void ``.

Категория — PCG.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bForce `` | `` bool `` | — | — |

`` /Script/PCG.PCGComponent:GenerateLocal ``

## `` PCGComponent:GetEditingMode ``

Возвращает текущий режим редактирования

Результат — `` EPCGEditorDirtyMode ``.

Категория — PCG|Advanced.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGComponent:GetEditingMode ``

## `` PCGComponent:GetGeneratedGraphOutput ``

Извлекает сгенерированные данные

Результат — `` FPCGDataCollection ``.

Категория — PCG.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGComponent:GetGeneratedGraphOutput ``

## `` PCGComponent:GetGraph ``

Возвращает базовый граф PCG для этого компонента.
Обратите внимание, что это не экземпляр графа в компоненте PCG, а ресурс графа PCG на вернем уровне иерархии экземпляров.
Если нужно задать параметры графа в компоненте, используйте экземпляр графа.

Результат — `` UPCGGraph* ``.

Категория — PCG.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGComponent:GetGraph ``

## `` PCGComponent:GetSerializedEditingMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` EPCGEditorDirtyMode ``.

Категория — PCG|Advanced.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGComponent:GetSerializedEditingMode ``

## `` PCGComponent:NotifyPropertiesChangedFromBlueprint ``

Уведомлять об изменении свойств, используемых в среде выполнения, что может привести к несохранённым данным и при необходимости вызвать процесс регенерации

Результат — `` void ``.

Категория — PCG.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/PCG.PCGComponent:NotifyPropertiesChangedFromBlueprint ``

## `` PCGComponent:SetEditingMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Advanced.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InEditingMode `` | `` EPCGEditorDirtyMode `` | — | — |
| `` InSerializedEditingMode `` | `` EPCGEditorDirtyMode `` | — | — |

`` /Script/PCG.PCGComponent:SetEditingMode ``

## `` PCGComponent:SetGraph ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG.

Флаги — RequiredAPI, Net, NetReliable, Native, Event, NetMulticast, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGraph `` | `` UPCGGraphInterface* `` | — | — |

`` /Script/PCG.PCGComponent:SetGraph ``

## `` PCGCustomHLSLSettings:DisplayNumElements1D ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Protected, Const.

`` /Script/PCG.PCGCustomHLSLSettings:DisplayNumElements1D ``

## `` PCGCustomHLSLSettings:DisplayNumElements2D ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Protected, Const.

`` /Script/PCG.PCGCustomHLSLSettings:DisplayNumElements2D ``

## `` PCGCustomHLSLSettings:DisplayNumElements3D ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Protected, Const.

`` /Script/PCG.PCGCustomHLSLSettings:DisplayNumElements3D ``

## `` PCGCustomHLSLSettings:GetAllowedInputTypes ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FPCGDataTypeIdentifier> ``.

Флаги — Final, Native, Static, Public, EditorOnly.

`` /Script/PCG.PCGCustomHLSLSettings:GetAllowedInputTypes ``

## `` PCGCustomHLSLSettings:GetAllowedOutputTypes ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FPCGDataTypeIdentifier> ``.

Флаги — Final, Native, Static, Public, EditorOnly.

`` /Script/PCG.PCGCustomHLSLSettings:GetAllowedOutputTypes ``

## `` PCGCustomHLSLSettings:GetInputPinNames ``

Список всех названий обычных контактов ввода.

Результат — `` TArray<FName> ``.

Флаги — Final, Native, Protected, EditorOnly, Const.

`` /Script/PCG.PCGCustomHLSLSettings:GetInputPinNames ``

## `` PCGCustomHLSLSettings:GetInputPinNamesAndNone ``

Список всех названий обычных контактов ввода с предшествующим \'Name_NONE\'.

Результат — `` TArray<FName> ``.

Флаги — Final, Native, Protected, EditorOnly, Const.

`` /Script/PCG.PCGCustomHLSLSettings:GetInputPinNamesAndNone ``

## `` PCGCustomHLSLSettings:SupportsComposition ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Static, Public, EditorOnly.

`` /Script/PCG.PCGCustomHLSLSettings:SupportsComposition ``

## `` PCGData:ConstMetadata ``

Операции с метаданными, которые должны быть реализованы, если данные поддерживают метаданные

Результат — `` UPCGMetadata* ``.

Категория — Metadata.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGData:ConstMetadata ``

## `` PCGData:MutableMetadata ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGMetadata* ``.

Категория — Metadata.

Флаги — Native, Public, BlueprintCallable.

`` /Script/PCG.PCGData:MutableMetadata ``

## `` PCGDataFromActorSettings:DisplayModeSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — RequiredAPI, Native, Protected, EditorOnly, Const.

`` /Script/PCG.PCGDataFromActorSettings:DisplayModeSettings ``

## `` PCGDataFunctionLibrary:AddToCollection ``

Добавляет объект данных в указанную коллекцию, что проще, чем создавать объект PCGTaggedData. Поля InTags могут быть пустыми.

Результат — `` void ``.

Категория — Data.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCollection `` | `` FPCGDataCollection `` | out, reference | — |
| `` InData `` | `` UPCGData* `` | const | — |
| `` InPinLabel `` | `` FName `` | — | — |
| `` InTags `` | `` TArray<FString> `` | — | — |

`` /Script/PCG.PCGDataFunctionLibrary:AddToCollection ``

## `` PCGDataFunctionLibrary:BreakTaggedData ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|TaggedData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TaggedData `` | `` FPCGTaggedData `` | out, reference, const | — |
| `` Data `` | `` UPCGData* `` | out | — |
| `` Tags `` | `` TSet<FString> `` | out | — |
| `` Pin `` | `` FName `` | out | — |
| `` bIsUsedMultipleTimes `` | `` bool `` | out | — |

`` /Script/PCG.PCGDataFunctionLibrary:BreakTaggedData ``

## `` PCGDataFunctionLibrary:GetAllSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FPCGTaggedData> ``.

Категория — Data.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCollection `` | `` FPCGDataCollection `` | out, reference, const | — |

`` /Script/PCG.PCGDataFunctionLibrary:GetAllSettings ``

## `` PCGDataFunctionLibrary:GetInputs ``

Методы схем для поддержки взаимодействия с FPCGDataCollection

Результат — `` TArray<FPCGTaggedData> ``.

Категория — Data.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCollection `` | `` FPCGDataCollection `` | out, reference, const | — |

`` /Script/PCG.PCGDataFunctionLibrary:GetInputs ``

## `` PCGDataFunctionLibrary:GetInputsByPinLabel ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FPCGTaggedData> ``.

Категория — Data.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCollection `` | `` FPCGDataCollection `` | out, reference, const | — |
| `` InPinLabel `` | `` FName `` | const | — |

`` /Script/PCG.PCGDataFunctionLibrary:GetInputsByPinLabel ``

## `` PCGDataFunctionLibrary:GetInputsByTag ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FPCGTaggedData> ``.

Категория — Data.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCollection `` | `` FPCGDataCollection `` | out, reference, const | — |
| `` InTag `` | `` FString `` | — | — |

`` /Script/PCG.PCGDataFunctionLibrary:GetInputsByTag ``

## `` PCGDataFunctionLibrary:GetParams ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FPCGTaggedData> ``.

Категория — Data.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCollection `` | `` FPCGDataCollection `` | out, reference, const | — |

`` /Script/PCG.PCGDataFunctionLibrary:GetParams ``

## `` PCGDataFunctionLibrary:GetParamsByPinLabel ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FPCGTaggedData> ``.

Категория — Data.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCollection `` | `` FPCGDataCollection `` | out, reference, const | — |
| `` InPinLabel `` | `` FName `` | const | — |

`` /Script/PCG.PCGDataFunctionLibrary:GetParamsByPinLabel ``

## `` PCGDataFunctionLibrary:GetParamsByTag ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FPCGTaggedData> ``.

Категория — Data.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCollection `` | `` FPCGDataCollection `` | out, reference, const | — |
| `` InTag `` | `` FString `` | — | — |

`` /Script/PCG.PCGDataFunctionLibrary:GetParamsByTag ``

## `` PCGDataFunctionLibrary:GetTypedInputs ``

Получает все входы заданного класса, также возвращая соответствующие помеченные данные в значении OutTaggedData

Результат — `` TArray<UPCGData*> ``.

Категория — Data.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCollection `` | `` FPCGDataCollection `` | out, reference, const | — |
| `` OutTaggedData `` | `` TArray<FPCGTaggedData> `` | out | — |
| `` InDataTypeClass `` | `` TSubclassOf<UPCGData> `` | — | `` None `` |

`` /Script/PCG.PCGDataFunctionLibrary:GetTypedInputs ``

## `` PCGDataFunctionLibrary:GetTypedInputsByPin ``

Получает все входы заданного класса и на заданном контакте, также возвращая соответствующие помеченные данные в значении OutTaggedData

Результат — `` TArray<UPCGData*> ``.

Категория — Data.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCollection `` | `` FPCGDataCollection `` | out, reference, const | — |
| `` InPin `` | `` FPCGPinProperties `` | out, reference, const | — |
| `` OutTaggedData `` | `` TArray<FPCGTaggedData> `` | out | — |
| `` InDataTypeClass `` | `` TSubclassOf<UPCGData> `` | — | `` None `` |

`` /Script/PCG.PCGDataFunctionLibrary:GetTypedInputsByPin ``

## `` PCGDataFunctionLibrary:GetTypedInputsByPinLabel ``

Получает все входы заданного класса и на метке заданного контакта, также возвращая соответствующие помеченные данные в значении OutTaggedData

Результат — `` TArray<UPCGData*> ``.

Категория — Data.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCollection `` | `` FPCGDataCollection `` | out, reference, const | — |
| `` InPinLabel `` | `` FName `` | — | — |
| `` OutTaggedData `` | `` TArray<FPCGTaggedData> `` | out | — |
| `` InDataTypeClass `` | `` TSubclassOf<UPCGData> `` | — | `` None `` |

`` /Script/PCG.PCGDataFunctionLibrary:GetTypedInputsByPinLabel ``

## `` PCGDataFunctionLibrary:GetTypedInputsByTag ``

Получает все входы заданного класса, при наличии метки также возвращая соответствующие помеченные данные в значении OutTaggedData

Результат — `` TArray<UPCGData*> ``.

Категория — Data.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCollection `` | `` FPCGDataCollection `` | out, reference, const | — |
| `` InTag `` | `` FString `` | — | — |
| `` OutTaggedData `` | `` TArray<FPCGTaggedData> `` | out | — |
| `` InDataTypeClass `` | `` TSubclassOf<UPCGData> `` | — | `` None `` |

`` /Script/PCG.PCGDataFunctionLibrary:GetTypedInputsByTag ``

## `` PCGDataFunctionLibrary:MakeTaggedData ``

В метаданных движка назначение этой функции не описано.

Результат — `` FPCGTaggedData ``.

Категория — PCG|TaggedData.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Data `` | `` UPCGData* `` | — | — |
| `` Tags `` | `` TSet<FString> `` | out, reference, const | — |
| `` Pin `` | `` FName `` | — | — |

`` /Script/PCG.PCGDataFunctionLibrary:MakeTaggedData ``

## `` PCGDataTypeIdentifierHelpers:GetIdentifierFromClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` FPCGDataTypeIdentifier ``.

Категория — PCG|PCGDataTypeIdentifier.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Class `` | `` TSubclassOf<UPCGData> `` | — | — |

`` /Script/PCG.PCGDataTypeIdentifierHelpers:GetIdentifierFromClass ``

## `` PCGDataTypeIdentifierHelpers:GetIdentifierFromLegacyType ``

В метаданных движка назначение этой функции не описано.

Результат — `` FPCGDataTypeIdentifier ``.

Категория — PCG|PCGDataTypeIdentifier.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LegacyDataType `` | `` EPCGExclusiveDataType `` | — | — |

`` /Script/PCG.PCGDataTypeIdentifierHelpers:GetIdentifierFromLegacyType ``

## `` PCGDataTypeIdentifierHelpers:IsComposition ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|PCGDataTypeIdentifier.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` This `` | `` FPCGDataTypeIdentifier `` | out, reference, const | — |

`` /Script/PCG.PCGDataTypeIdentifierHelpers:IsComposition ``

## `` PCGDataTypeIdentifierHelpers:IsIdentical ``

Возвращает true, если и идентификаторы, и подтипы совпадают.

Результат — `` bool ``.

Категория — PCG|PCGDataTypeIdentifier.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` This `` | `` FPCGDataTypeIdentifier `` | out, reference, const | — |
| `` Other `` | `` FPCGDataTypeIdentifier `` | out, reference, const | — |

`` /Script/PCG.PCGDataTypeIdentifierHelpers:IsIdentical ``

## `` PCGDataTypeIdentifierHelpers:IsSameType ``

Возвращает true, если совпадают идентификаторы, при этом подтипы могут не совпадать.

Результат — `` bool ``.

Категория — PCG|PCGDataTypeIdentifier.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` This `` | `` FPCGDataTypeIdentifier `` | out, reference, const | — |
| `` Other `` | `` FPCGDataTypeIdentifier `` | out, reference, const | — |

`` /Script/PCG.PCGDataTypeIdentifierHelpers:IsSameType ``

## `` PCGDataTypeIdentifierHelpers:IsValid ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|PCGDataTypeIdentifier.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` This `` | `` FPCGDataTypeIdentifier `` | out, reference, const | — |

`` /Script/PCG.PCGDataTypeIdentifierHelpers:IsValid ``

## `` PCGDeterminismTestBlueprintBase:ExecuteTest ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Determinism.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, BlueprintCallable, BlueprintEvent, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPCGNode `` | `` UPCGNode* `` | const | — |
| `` InOutTestResult `` | `` FDeterminismTestResult `` | out, reference | — |

`` /Script/PCG.PCGDeterminismTestBlueprintBase:ExecuteTest ``

## `` PCGDifferenceData:Initialize ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — SpatialData.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InData `` | `` UPCGSpatialData* `` | const | — |

`` /Script/PCG.PCGDifferenceData:Initialize ``

## `` PCGDifferenceData:K2_AddDifference ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — SpatialData.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDifference `` | `` UPCGSpatialData* `` | const | — |

`` /Script/PCG.PCGDifferenceData:K2_AddDifference ``

## `` PCGDifferenceData:SetDensityFunction ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDensityFunction `` | `` EPCGDifferenceDensityFunction `` | — | — |

`` /Script/PCG.PCGDifferenceData:SetDensityFunction ``

## `` PCGDynamicMeshData:K2_Initialize ``

Инициализировать данные динамической сетки из входного объекта динамической сетки.
Если входная динамическая сетка не будет повторно использоваться после текущей инициализации, для параметра возможности получать во владение можно установить значение true. Важно помнить, что это
переведёт предыдущий объект в недопустимое состояние.
Можно также передать массив материалов, соответствующих материалам, на которые ссылается динамическая сетка.

Результат — `` void ``.

Категория — DynamicMesh.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMesh `` | `` UDynamicMesh* `` | — | — |
| `` InMaterials `` | `` TArray<UMaterialInterface*> `` | out, reference, const | — |
| `` bCanTakeOwnership `` | `` bool `` | — | `` false `` |

`` /Script/PCG.PCGDynamicMeshData:K2_Initialize ``

## `` PCGDynamicMeshData:SetMaterials ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — DynamicMesh.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMaterials `` | `` TArray<UMaterialInterface*> `` | out, reference, const | — |

`` /Script/PCG.PCGDynamicMeshData:SetMaterials ``

## `` PCGEdge:GetInputNode ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGNode* ``.

Категория — Properties.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGEdge:GetInputNode ``

## `` PCGEdge:GetInputPinLabel ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — Properties.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGEdge:GetInputPinLabel ``

## `` PCGEdge:GetOutputNode ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGNode* ``.

Категория — Properties.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGEdge:GetOutputNode ``

## `` PCGEdge:GetOutputPinLabel ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — Properties.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGEdge:GetOutputPinLabel ``

## `` PCGFunctionPrototypes:PrototypeWithNoParams ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Private.

`` /Script/PCG.PCGFunctionPrototypes:PrototypeWithNoParams ``

## `` PCGFunctionPrototypes:PrototypeWithPointAndMetadata ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Private.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | — | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |

`` /Script/PCG.PCGFunctionPrototypes:PrototypeWithPointAndMetadata ``

## `` PCGGenerateGraphAsync:GenerateGraphAsync ``

Активирует асинхронную генерацию автономного графа PCG.

@param Graph Генерируемый граф.
@param Seed Начальное значение, используемое для генерации графа.

Результат — `` UPCGGenerateGraphAsync* ``.

Категория — PCG|Helpers.

Флаги — Final, Native, Static, Private, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Graph `` | `` UPCGGraphInterface* `` | — | — |
| `` Seed `` | `` int32 `` | — | `` 42 `` |

`` /Script/PCG.PCGGenerateGraphAsync:GenerateGraphAsync ``

## `` PCGGraph:AddEdge ``

Добавляет направленное ребро в граф. Возвращает узел "To" для упрощения создания цепочки

Результат — `` UPCGNode* ``.

Категория — Graph.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` From `` | `` UPCGNode* `` | — | — |
| `` FromPinLabel `` | `` FName `` | out, reference, const | — |
| `` To `` | `` UPCGNode* `` | — | — |
| `` ToPinLabel `` | `` FName `` | out, reference, const | — |

`` /Script/PCG.PCGGraph:AddEdge ``

## `` PCGGraph:AddNodeCopy ``

Создаёт узел и копирует входные параметры. Возвращает созданный узел.

Результат — `` UPCGNode* ``.

Категория — Graph.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` UPCGSettings* `` | const | — |
| `` DefaultNodeSettings `` | `` UPCGSettings* `` | out | — |

`` /Script/PCG.PCGGraph:AddNodeCopy ``

## `` PCGGraph:AddNodeInstance ``

Создаёт узел, содержащий экземпляр указанных параметров. Возвращает созданный узел.

Результат — `` UPCGNode* ``.

Категория — Graph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` UPCGSettings* `` | — | — |

`` /Script/PCG.PCGGraph:AddNodeInstance ``

## `` PCGGraph:AddNodeOfType ``

Создаёт узел по умолчанию на основе требуемого класса настроек. Возвращает только что созданный узел.

Результат — `` UPCGNode* ``.

Категория — Graph.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettingsClass `` | `` TSubclassOf<UPCGSettings> `` | — | — |
| `` DefaultNodeSettings `` | `` UPCGSettings* `` | out | — |

`` /Script/PCG.PCGGraph:AddNodeOfType ``

## `` PCGGraph:CanEditHierarchicalGeneration ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Native, Protected, EditorOnly, Const.

`` /Script/PCG.PCGGraph:CanEditHierarchicalGeneration ``

## `` PCGGraph:CanToggleStandaloneGraph ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Native, Protected, EditorOnly, Const.

`` /Script/PCG.PCGGraph:CanToggleStandaloneGraph ``

## `` PCGGraph:ForceNotificationForEditor ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Graph|Advanced.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChangeType `` | `` EPCGChangeType `` | — | `` Structural `` |

`` /Script/PCG.PCGGraph:ForceNotificationForEditor ``

## `` PCGGraph:GetAllEdges ``

Возвращает все края графа

Результат — `` TArray<UPCGEdge*> ``.

Категория — Graph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGGraph:GetAllEdges ``

## `` PCGGraph:GetInputNode ``

Возвращает входной узел графа

Результат — `` UPCGNode* ``.

Категория — Graph.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGGraph:GetInputNode ``

## `` PCGGraph:GetOutputNode ``

Возвращает выходной узел графа

Результат — `` UPCGNode* ``.

Категория — Graph.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGGraph:GetOutputNode ``

## `` PCGGraph:IsEmbeddedSubgraph ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Public, Const.

`` /Script/PCG.PCGGraph:IsEmbeddedSubgraph ``

## `` PCGGraph:RemoveEdge ``

Удаляет ребро из графа. @return Принимает значение true при удалении ребра.

Результат — `` bool ``.

Категория — Graph.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` From `` | `` UPCGNode* `` | — | — |
| `` FromLabel `` | `` FName `` | out, reference, const | — |
| `` To `` | `` UPCGNode* `` | — | — |
| `` ToLabel `` | `` FName `` | out, reference, const | — |

`` /Script/PCG.PCGGraph:RemoveEdge ``

## `` PCGGraph:RemoveNode ``

Удаляет узел из графа.

Результат — `` void ``.

Категория — Graph.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNode `` | `` UPCGNode* `` | — | — |

`` /Script/PCG.PCGGraph:RemoveNode ``

## `` PCGGraph:RemoveNodes ``

Массовое удаление узлов с целью избежать постоянной отправки уведомлений в мир.

Результат — `` void ``.

Категория — Graph.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodes `` | `` TArray<UPCGNode*> `` | out | — |

`` /Script/PCG.PCGGraph:RemoveNodes ``

## `` PCGGraph:ShowGraphCustomization ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Native, Protected, EditorOnly, Const.

`` /Script/PCG.PCGGraph:ShowGraphCustomization ``

## `` PCGGraph:ShowToolData ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Native, Protected, EditorOnly, Const.

`` /Script/PCG.PCGGraph:ShowToolData ``

## `` PCGGraph:SupportHierarchicalGeneration ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Native, Protected, EditorOnly, Const.

`` /Script/PCG.PCGGraph:SupportHierarchicalGeneration ``

## `` PCGGraph:UserParametersCanRemoveProperty ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Protected, HasDefaults, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPropertyID `` | `` FGuid `` | — | — |
| `` InPropertyName `` | `` FName `` | — | — |

`` /Script/PCG.PCGGraph:UserParametersCanRemoveProperty ``

## `` PCGGraph:UserParametersIsPinTypeAccepted ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Protected, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPinType `` | `` FEdGraphPinType `` | — | — |
| `` bIsChild `` | `` bool `` | — | — |

`` /Script/PCG.PCGGraph:UserParametersIsPinTypeAccepted ``

## `` PCGGraphInputOutputSettings:SupportsComposition ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Static, Public, EditorOnly.

`` /Script/PCG.PCGGraphInputOutputSettings:SupportsComposition ``

## `` PCGGraphInstance:GraphAssetFilter ``

Поскольку узлы подграфа содержат экземпляры графа, делегирование выбора не может быть выполнено в другом месте, поэтому данная функция вызывается при открытии диалогового окна и перенаправляется к персонализации графа, если применяется фильтрация.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/PCG.PCGGraphInstance:GraphAssetFilter ``

## `` PCGGraphInstance:ShouldShowGraphProperty ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Native, Public, EditorOnly, Const.

`` /Script/PCG.PCGGraphInstance:ShouldShowGraphProperty ``

## `` PCGGraphInstance:ShowToolDataOverrides ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Public, EditorOnly, Const.

`` /Script/PCG.PCGGraphInstance:ShowToolDataOverrides ``

## `` PCGGraphInterface:AreOverridesEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Native, Protected, EditorOnly, Const.

`` /Script/PCG.PCGGraphInterface:AreOverridesEnabled ``

## `` PCGGraphInterface:GetConstPCGGraph ``

Вернуть базовый граф PCG для этого интерфейса.

Результат — `` UPCGGraph* ``.

Категория — Graph.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGGraphInterface:GetConstPCGGraph ``

## `` PCGGraphInterface:GetMutablePCGGraph ``

Вернуть базовый граф PCG для этого интерфейса.

Результат — `` UPCGGraph* ``.

Категория — Graph.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/PCG.PCGGraphInterface:GetMutablePCGGraph ``

## `` PCGGraphInterface:GetUserParameterHierarchyRoot ``

В метаданных движка назначение этой функции не описано.

Результат — `` UObject* ``.

Флаги — RequiredAPI, Native, Public, EditorOnly, Const.

`` /Script/PCG.PCGGraphInterface:GetUserParameterHierarchyRoot ``

## `` PCGGraphInterface:IsExportToLibraryEnabled ``

По умолчанию экспорт в библиотеку видим только графам, которые являются ресурсами, но при необходимости такую видимость можно отключить или включить.

Результат — `` bool ``.

Флаги — Native, Protected, EditorOnly, Const.

`` /Script/PCG.PCGGraphInterface:IsExportToLibraryEnabled ``

## `` PCGGraphInterface:IsStandaloneGraph ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public, EditorOnly, Const.

`` /Script/PCG.PCGGraphInterface:IsStandaloneGraph ``

## `` PCGGraphInterface:IsTemplatePropertyEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Native, Protected, EditorOnly, Const.

`` /Script/PCG.PCGGraphInterface:IsTemplatePropertyEnabled ``

## `` PCGGraphParametersHelpers:GetBoolParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetBoolParameter ``

## `` PCGGraphParametersHelpers:GetByteParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` uint8 ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetByteParameter ``

## `` PCGGraphParametersHelpers:GetClassParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` UClass* ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetClassParameter ``

## `` PCGGraphParametersHelpers:GetDoubleParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` double ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetDoubleParameter ``

## `` PCGGraphParametersHelpers:GetEnumParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` uint8 ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetEnumParameter ``

## `` PCGGraphParametersHelpers:GetFloatParameter ``

Блоки получения значений

Результат — `` float ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetFloatParameter ``

## `` PCGGraphParametersHelpers:GetInt32Parameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetInt32Parameter ``

## `` PCGGraphParametersHelpers:GetInt64Parameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` int64 ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetInt64Parameter ``

## `` PCGGraphParametersHelpers:GetNameParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetNameParameter ``

## `` PCGGraphParametersHelpers:GetObjectParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` UObject* ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetObjectParameter ``

## `` PCGGraphParametersHelpers:GetQuaternionParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` FQuat ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetQuaternionParameter ``

## `` PCGGraphParametersHelpers:GetRotatorParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRotator ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetRotatorParameter ``

## `` PCGGraphParametersHelpers:GetSoftClassParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` TSoftClassPtr<UObject>  ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetSoftClassParameter ``

## `` PCGGraphParametersHelpers:GetSoftObjectParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` TSoftObjectPtr<UObject> ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetSoftObjectParameter ``

## `` PCGGraphParametersHelpers:GetSoftObjectPathParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` FSoftObjectPath ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetSoftObjectPathParameter ``

## `` PCGGraphParametersHelpers:GetStringParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetStringParameter ``

## `` PCGGraphParametersHelpers:GetTransformParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` FTransform ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetTransformParameter ``

## `` PCGGraphParametersHelpers:GetVector2DParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector2D ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetVector2DParameter ``

## `` PCGGraphParametersHelpers:GetVector4Parameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector4 ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetVector4Parameter ``

## `` PCGGraphParametersHelpers:GetVectorParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:GetVectorParameter ``

## `` PCGGraphParametersHelpers:IsOverridden ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:IsOverridden ``

## `` PCGGraphParametersHelpers:SetBoolParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` bValue `` | `` bool `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetBoolParameter ``

## `` PCGGraphParametersHelpers:SetByteParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` uint8 `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetByteParameter ``

## `` PCGGraphParametersHelpers:SetClassParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` UClass* `` | — | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetClassParameter ``

## `` PCGGraphParametersHelpers:SetDoubleParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` double `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetDoubleParameter ``

## `` PCGGraphParametersHelpers:SetEnumParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` uint8 `` | const | — |
| `` Enum `` | `` UEnum* `` | const | `` None `` |

`` /Script/PCG.PCGGraphParametersHelpers:SetEnumParameter ``

## `` PCGGraphParametersHelpers:SetFloatParameter ``

Блоки установки значений

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` float `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetFloatParameter ``

## `` PCGGraphParametersHelpers:SetInt32Parameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` int32 `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetInt32Parameter ``

## `` PCGGraphParametersHelpers:SetInt64Parameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` int64 `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetInt64Parameter ``

## `` PCGGraphParametersHelpers:SetNameParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` FName `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetNameParameter ``

## `` PCGGraphParametersHelpers:SetObjectParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` UObject* `` | — | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetObjectParameter ``

## `` PCGGraphParametersHelpers:SetQuaternionParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` FQuat `` | out, reference, const | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetQuaternionParameter ``

## `` PCGGraphParametersHelpers:SetRotatorParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` FRotator `` | out, reference, const | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetRotatorParameter ``

## `` PCGGraphParametersHelpers:SetSoftClassParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` TSoftClassPtr<UObject>  `` | out, reference, const | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetSoftClassParameter ``

## `` PCGGraphParametersHelpers:SetSoftObjectParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` TSoftObjectPtr<UObject> `` | out, reference, const | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetSoftObjectParameter ``

## `` PCGGraphParametersHelpers:SetSoftObjectPathParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` FSoftObjectPath `` | out, reference, const | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetSoftObjectPathParameter ``

## `` PCGGraphParametersHelpers:SetStringParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` FString `` | const | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetStringParameter ``

## `` PCGGraphParametersHelpers:SetTransformParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` FTransform `` | out, reference, const | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetTransformParameter ``

## `` PCGGraphParametersHelpers:SetVector2DParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` FVector2D `` | out, reference, const | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetVector2DParameter ``

## `` PCGGraphParametersHelpers:SetVector4Parameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` FVector4 `` | out, reference, const | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetVector4Parameter ``

## `` PCGGraphParametersHelpers:SetVectorParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Graph Parameters.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GraphInterface `` | `` UPCGGraphInterface* `` | — | — |
| `` Name `` | `` FName `` | const | — |
| `` Value `` | `` FVector `` | out, reference, const | — |

`` /Script/PCG.PCGGraphParametersHelpers:SetVectorParameter ``

## `` PCGInstanceDataPackerBase:AddTypeToPacking ``

Интерпретирует Metadata TypeId и увеличивает OutPackedCustomData.NumCustomDataFloats соответствующим образом. Возвращает false, если тип не может быть интерпретирован.

Результат — `` bool ``.

Категория — InstancePacking.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TypeId `` | `` int32 `` | — | — |
| `` OutPackedCustomData `` | `` FPCGPackedCustomData `` | out | — |

`` /Script/PCG.PCGInstanceDataPackerBase:AddTypeToPacking ``

## `` PCGInstanceDataPackerBase:PackCustomDataFromAttributes ``

Построить PackedCustomData, обрабатывая каждый атрибут последовательно для каждой точки в InstanceList

Результат — `` void ``.

Категория — InstancePacking.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InstanceList `` | `` FPCGMeshInstanceList `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` OutPackedCustomData `` | `` FPCGPackedCustomData `` | out | — |

`` /Script/PCG.PCGInstanceDataPackerBase:PackCustomDataFromAttributes ``

## `` PCGInstanceDataPackerBase:PackInstances ``

Определяет стратегию для настраиваемой упаковки данных с плавающей запятой (H)ISM

Результат — `` void ``.

Категория — InstancePacking.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FPCGContext `` | out | — |
| `` InSpatialData `` | `` UPCGSpatialData* `` | const | — |
| `` InstanceList `` | `` FPCGMeshInstanceList `` | out, reference, const | — |
| `` OutPackedCustomData `` | `` FPCGPackedCustomData `` | out | — |

`` /Script/PCG.PCGInstanceDataPackerBase:PackInstances ``

## `` PCGIntersectionData:Initialize ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — SpatialData.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InA `` | `` UPCGSpatialData* `` | const | — |
| `` InB `` | `` UPCGSpatialData* `` | const | — |

`` /Script/PCG.PCGIntersectionData:Initialize ``

## `` PCGLandscapeCache:ClearCache ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Landscape Cache.

Флаги — Final, Native, Public.

`` /Script/PCG.PCGLandscapeCache:ClearCache ``

## `` PCGLandscapeCache:PrimeCache ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Landscape Cache.

Флаги — Final, Native, Public.

`` /Script/PCG.PCGLandscapeCache:PrimeCache ``

## `` PCGManagedComponent:SetGeneratedComponentFromBP ``

При создании компонентов из схемы Blueprint они автоматически помечаются как созданные сценарием конструирования, что делает их переходными и несовместимыми с рабочим процессом PCG.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Private, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGeneratedComponent `` | `` TSoftObjectPtr<UActorComponent> `` | — | — |

`` /Script/PCG.PCGManagedComponent:SetGeneratedComponentFromBP ``

## `` PCGManagedComponentList:SetGeneratedComponentsFromBP ``

При создании компонентов из схемы Blueprint они автоматически помечаются как созданные сценарием конструирования, что делает их переходными и несовместимыми с рабочим процессом PCG.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGeneratedComponent `` | `` TArray<TSoftObjectPtr<UActorComponent> > `` | out, reference, const | — |

`` /Script/PCG.PCGManagedComponentList:SetGeneratedComponentsFromBP ``

## `` PCGMatchAndSetBase:MatchAndSet ``

Основная функция для обработки точек и их прохождения через логику сопоставления и установки.

Результат — `` void ``.

Категория — Selection.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FPCGContext `` | out, reference | — |
| `` InSettings `` | `` UPCGPointMatchAndSetSettings* `` | const | — |
| `` InPointData `` | `` UPCGPointData* `` | const | — |
| `` OutPointData `` | `` UPCGPointData* `` | — | — |

`` /Script/PCG.PCGMatchAndSetBase:MatchAndSet ``

## `` PCGMatchAndSetBase:ValidatePreconditions ``

Предварительная проверка для предотвращения проблем, связанных с отсутствием в данных необходимой информации для выполнения операции

Результат — `` bool ``.

Категория — Selection.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointData `` | `` UPCGPointData* `` | const | — |

`` /Script/PCG.PCGMatchAndSetBase:ValidatePreconditions ``

## `` PCGMetadata:AccumulatePointWeightedAttributes ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPoint `` | `` FPCGPoint `` | out, reference, const | — |
| `` InMetadata `` | `` UPCGMetadata* `` | const | — |
| `` Weight `` | `` float `` | — | — |
| `` bSetNonInterpolableAttributes `` | `` bool `` | — | — |
| `` OutPoint `` | `` FPCGPoint `` | out, reference | — |

`` /Script/PCG.PCGMetadata:AccumulatePointWeightedAttributes ``

## `` PCGMetadata:AccumulateWeightedAttributesByKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | — | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` Weight `` | `` float `` | — | — |
| `` bSetNonInterpolableAttributes `` | `` bool `` | — | — |
| `` TargetKey `` | `` int64 `` | — | — |
| `` OutKey `` | `` int64 `` | out | — |

`` /Script/PCG.PCGMetadata:AccumulateWeightedAttributesByKey ``

## `` PCGMetadata:AddAttributes ``

Создаёт отсутствующие атрибуты из других метаданных, если они в настоящее время отсутствуют. Обратите внимание, что значения при этом не копируются

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOther `` | `` UPCGMetadata* `` | const | — |

`` /Script/PCG.PCGMetadata:AddAttributes ``

## `` PCGMetadata:AddAttributesFiltered ``

Создаёт отсутствующие атрибуты из других метаданных, если они в настоящее время отсутствуют; значения при этом не копируются.
@param InOther               Другие метаданные, используемые для получения из них списка атрибутов.
@param InFilteredAttributes  Опциональный список атрибутов, исключаемых из списка добавляемых или включаемых в него.
@param InFilterMode          Определяет операцию фильтрации атрибутов.
@param InMatchOperator       Как сопоставлять имена для фильтрации

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOther `` | `` UPCGMetadata* `` | const | — |
| `` InFilteredAttributes `` | `` TSet<FName> `` | out, reference, const | — |
| `` InFilterMode `` | `` EPCGMetadataFilterMode `` | — | `` ExcludeAttributes `` |
| `` InMatchOperator `` | `` EPCGStringMatchingOperator `` | — | `` Equal `` |

`` /Script/PCG.PCGMetadata:AddAttributesFiltered ``

## `` PCGMetadata:AddEntry ``

Добавляет уникальный ключ записи в метаданные

Результат — `` int64 ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParentEntryKey `` | `` int64 `` | — | `` -1 `` |

`` /Script/PCG.PCGMetadata:AddEntry ``

## `` PCGMetadata:BP_AddAttribute ``

Создаёт отсутствующий атрибут из других метаданных, если он в настоящее время отсутствует. Обратите внимание, что значения при этом не копируются

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOther `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadata:BP_AddAttribute ``

## `` PCGMetadata:BP_ClearAttribute ``

Очистить / повторно инициализировать атрибут

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeToClear `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadata:BP_ClearAttribute ``

## `` PCGMetadata:BP_CopyAttribute ``

Копирует атрибут из другого элемента метаданных, включая записи и значения. Предупреждение: предназначается для работы с одним и тем же набором данных

Результат — `` void ``.

Категория — PCG|Metadata|Advanced.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOther `` | `` UPCGMetadata* `` | const | — |
| `` AttributeToCopy `` | `` FName `` | — | — |
| `` NewAttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadata:BP_CopyAttribute ``

## `` PCGMetadata:BP_CopyExistingAttribute ``

Копировать атрибут

Результат — `` bool ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeToCopy `` | `` FName `` | — | — |
| `` NewAttributeName `` | `` FName `` | — | — |
| `` bKeepParent `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGMetadata:BP_CopyExistingAttribute ``

## `` PCGMetadata:BP_DeleteAttribute ``

Удалить/скрыть атрибут // Из-за наследования потоков можно скрыть родительский поток и удалять только локальные потоки

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadata:BP_DeleteAttribute ``

## `` PCGMetadata:BP_GetConstMetadataDomain ``

Возвращает константную область метаданных. Позволяет считывать атрибуты. Создание/установка завершатся ошибкой.

Результат — `` FPCGMetadataDomainHandle ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Private, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMetadataDomainID `` | `` FPCGMetadataDomainID `` | out, reference, const | — |

`` /Script/PCG.PCGMetadata:BP_GetConstMetadataDomain ``

## `` PCGMetadata:BP_GetMetadataDomain ``

Возвращает изменяемую область метаданных. Позволяет создавать, получать и задавать атрибуты. Эту функцию не следует вызывать для входных данных (так как входные данные являются константными).

Результат — `` FPCGMetadataDomainHandle ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMetadataDomainID `` | `` FPCGMetadataDomainID `` | out, reference, const | — |

`` /Script/PCG.PCGMetadata:BP_GetMetadataDomain ``

## `` PCGMetadata:BP_HasAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadata:BP_HasAttribute ``

## `` PCGMetadata:BP_RenameAttribute ``

Переименовать атрибут

Результат — `` bool ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeToRename `` | `` FName `` | — | — |
| `` NewAttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadata:BP_RenameAttribute ``

## `` PCGMetadata:CopyAttributes ``

Копирует атрибуты из других метаданных, включая записи и значения. Предупреждение: предназначено для работы с одним и тем же набором данных

Результат — `` void ``.

Категория — PCG|Metadata|Advanced.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOther `` | `` UPCGMetadata* `` | const | — |

`` /Script/PCG.PCGMetadata:CopyAttributes ``

## `` PCGMetadata:CreateBoolAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGMetadata* ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` bool `` | — | — |
| `` bAllowsInterpolation `` | `` bool `` | — | — |
| `` bOverrideParent `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGMetadata:CreateBoolAttribute ``

## `` PCGMetadata:CreateDoubleAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGMetadata* ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` double `` | — | — |
| `` bAllowsInterpolation `` | `` bool `` | — | — |
| `` bOverrideParent `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGMetadata:CreateDoubleAttribute ``

## `` PCGMetadata:CreateFloatAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGMetadata* ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` float `` | — | — |
| `` bAllowsInterpolation `` | `` bool `` | — | — |
| `` bOverrideParent `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGMetadata:CreateFloatAttribute ``

## `` PCGMetadata:CreateInteger32Attribute ``

TODO: эта функция будет перемещена в конец класса перед фиксацией, так как её поддержка будет прекращена.

Результат — `` UPCGMetadata* ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` int32 `` | — | — |
| `` bAllowsInterpolation `` | `` bool `` | — | — |
| `` bOverrideParent `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGMetadata:CreateInteger32Attribute ``

## `` PCGMetadata:CreateInteger64Attribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGMetadata* ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` int64 `` | — | — |
| `` bAllowsInterpolation `` | `` bool `` | — | — |
| `` bOverrideParent `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGMetadata:CreateInteger64Attribute ``

## `` PCGMetadata:CreateNameAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGMetadata* ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FName `` | — | — |
| `` bAllowsInterpolation `` | `` bool `` | — | — |
| `` bOverrideParent `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGMetadata:CreateNameAttribute ``

## `` PCGMetadata:CreateQuatAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGMetadata* ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FQuat `` | — | — |
| `` bAllowsInterpolation `` | `` bool `` | — | — |
| `` bOverrideParent `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGMetadata:CreateQuatAttribute ``

## `` PCGMetadata:CreateRotatorAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGMetadata* ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FRotator `` | — | — |
| `` bAllowsInterpolation `` | `` bool `` | — | — |
| `` bOverrideParent `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGMetadata:CreateRotatorAttribute ``

## `` PCGMetadata:CreateSoftClassPathAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGMetadata* ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FSoftClassPath `` | out, reference, const | — |
| `` bAllowsInterpolation `` | `` bool `` | — | — |
| `` bOverrideParent `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGMetadata:CreateSoftClassPathAttribute ``

## `` PCGMetadata:CreateSoftObjectPathAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGMetadata* ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FSoftObjectPath `` | out, reference, const | — |
| `` bAllowsInterpolation `` | `` bool `` | — | — |
| `` bOverrideParent `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGMetadata:CreateSoftObjectPathAttribute ``

## `` PCGMetadata:CreateStringAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGMetadata* ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FString `` | — | — |
| `` bAllowsInterpolation `` | `` bool `` | — | — |
| `` bOverrideParent `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGMetadata:CreateStringAttribute ``

## `` PCGMetadata:CreateTransformAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGMetadata* ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FTransform `` | — | — |
| `` bAllowsInterpolation `` | `` bool `` | — | — |
| `` bOverrideParent `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGMetadata:CreateTransformAttribute ``

## `` PCGMetadata:CreateVector2Attribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGMetadata* ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FVector2D `` | — | — |
| `` bAllowsInterpolation `` | `` bool `` | — | — |
| `` bOverrideParent `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGMetadata:CreateVector2Attribute ``

## `` PCGMetadata:CreateVector4Attribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGMetadata* ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FVector4 `` | — | — |
| `` bAllowsInterpolation `` | `` bool `` | — | — |
| `` bOverrideParent `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGMetadata:CreateVector4Attribute ``

## `` PCGMetadata:CreateVectorAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGMetadata* ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeName `` | `` FName `` | — | — |
| `` DefaultValue `` | `` FVector `` | — | — |
| `` bAllowsInterpolation `` | `` bool `` | — | — |
| `` bOverrideParent `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGMetadata:CreateVectorAttribute ``

## `` PCGMetadata:Flatten ``

Отсоединяет текущие метаданные, сглаживая атрибуты (значения, записи и т. д.) с возможным сжатием данных для удаления неиспользуемых значений.

Результат — `` void ``.

Категория — PCG|Metadata|Advanced.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/PCG.PCGMetadata:Flatten ``

## `` PCGMetadata:GetAttributeCount ``

Вернуть количество атрибутов в этих метаданных.

Результат — `` int32 ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGMetadata:GetAttributeCount ``

## `` PCGMetadata:GetAttributes ``

Получить названия и типы всех атрибутов в домене по умолчанию. Если вам нужны все атрибуты для всех доменов, используйте GetAllAttributes.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeNames `` | `` TArray<FName> `` | out | — |
| `` AttributeTypes `` | `` TArray<EPCGMetadataTypes> `` | out | — |

`` /Script/PCG.PCGMetadata:GetAttributes ``

## `` PCGMetadata:GetItemCountForChild ``

Возвращать количество записей в метаданных, включая родительские записи.

Результат — `` int64 ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGMetadata:GetItemCountForChild ``

## `` PCGMetadata:HasCommonAttributes ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMetadata `` | `` UPCGMetadata* `` | const | — |

`` /Script/PCG.PCGMetadata:HasCommonAttributes ``

## `` PCGMetadata:Initialize ``

Инициализирует метаданные из родительских метаданных, если таковые имеются (может иметь нулевое значение). Копирует атрибуты и значения.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParent `` | `` UPCGMetadata* `` | const | — |

`` /Script/PCG.PCGMetadata:Initialize ``

## `` PCGMetadata:InitializeWithAttributeFilter ``

Инициализирует метаданные из родительских метаданных. Копирует атрибуты и значения.
@param InParent              Родительские метаданные для использования в качестве шаблона (при наличии). Могут быть пустыми (null).
@param InFilteredAttributes  Опциональный список атрибутов, исключаемых из списка добавляемых или включаемых в него при добавлении атрибутов от родительского элемента.
@param InFilterMode          Определяет операцию фильтрации атрибутов.
@param InMatchOperator       Как сопоставлять имена для фильтрации

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParent `` | `` UPCGMetadata* `` | const | — |
| `` InFilteredAttributes `` | `` TSet<FName> `` | out, reference, const | — |
| `` InFilterMode `` | `` EPCGMetadataFilterMode `` | — | `` ExcludeAttributes `` |
| `` InMatchOperator `` | `` EPCGStringMatchingOperator `` | — | `` Equal `` |

`` /Script/PCG.PCGMetadata:InitializeWithAttributeFilter ``

## `` PCGMetadata:K2_InitializeAsCopy ``

Инициализирует метаданные из родительских метаданных, копируя в них все атрибуты.
@param InMetadataToCopy Метаданные для копирования
@param InOptionalEntriesToCopy Необязательный массив, содержащий ключи для перезаписи. Этот порядок массивов будет соблюдаться, поэтому его также можно использовать для изменения порядка записей. Если он пуст, скопировать их все.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMetadataToCopy `` | `` UPCGMetadata* `` | const | — |
| `` InOptionalEntriesToCopy `` | `` TArray<int64> `` | out, reference, const | — |

`` /Script/PCG.PCGMetadata:K2_InitializeAsCopy ``

## `` PCGMetadata:K2_InitializeAsCopyWithAttributeFilter ``

Инициализирует метаданные из родительских метаданных, копируя в них только отфильтрованные атрибуты
@param InMetadataToCopy         Метаданные для копирования
@param InFilteredAttributes     Атрибуты, которые нужно сохранить или исключить, могут быть пустыми.
@param InOptionalEntriesToCopy  Необязательный массив, содержащий ключи для перезаписи. Этот порядок массивов будет соблюдаться, поэтому его также можно использовать для изменения порядка записей. Если он пуст, скопировать их все.
@param InFilterMode             Выполнить фильтрацию, чтобы узнать, следует ли сохранить или исключить InFilteredAttributes.
@param InMatchOperator          Как сопоставлять имена для фильтрации

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMetadataToCopy `` | `` UPCGMetadata* `` | const | — |
| `` InFilteredAttributes `` | `` TSet<FName> `` | out, reference, const | — |
| `` InOptionalEntriesToCopy `` | `` TArray<int64> `` | out, reference, const | — |
| `` InFilterMode `` | `` EPCGMetadataFilterMode `` | — | `` ExcludeAttributes `` |
| `` InMatchOperator `` | `` EPCGStringMatchingOperator `` | — | `` Equal `` |

`` /Script/PCG.PCGMetadata:K2_InitializeAsCopyWithAttributeFilter ``

## `` PCGMetadata:MergeAttributesByKey ``

Версии, совместимые со схемами

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KeyA `` | `` int64 `` | — | — |
| `` MetadataA `` | `` UPCGMetadata* `` | const | — |
| `` KeyB `` | `` int64 `` | — | — |
| `` MetadataB `` | `` UPCGMetadata* `` | const | — |
| `` TargetKey `` | `` int64 `` | — | — |
| `` Op `` | `` EPCGMetadataOp `` | — | — |
| `` OutKey `` | `` int64 `` | out | — |

`` /Script/PCG.PCGMetadata:MergeAttributesByKey ``

## `` PCGMetadata:MergePointAttributes ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PointA `` | `` FPCGPoint `` | out, reference, const | — |
| `` MetadataA `` | `` UPCGMetadata* `` | const | — |
| `` PointB `` | `` FPCGPoint `` | out, reference, const | — |
| `` MetadataB `` | `` UPCGMetadata* `` | const | — |
| `` TargetPoint `` | `` FPCGPoint `` | out, reference | — |
| `` Op `` | `` EPCGMetadataOp `` | — | — |

`` /Script/PCG.PCGMetadata:MergePointAttributes ``

## `` PCGMetadata:ResetPointWeightedAttributes ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutPoint `` | `` FPCGPoint `` | out | — |

`` /Script/PCG.PCGMetadata:ResetPointWeightedAttributes ``

## `` PCGMetadata:ResetWeightedAttributesByKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetKey `` | `` int64 `` | — | — |
| `` OutKey `` | `` int64 `` | out | — |

`` /Script/PCG.PCGMetadata:ResetWeightedAttributesByKey ``

## `` PCGMetadata:SetAttributesByKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | — | — |
| `` InMetadata `` | `` UPCGMetadata* `` | const | — |
| `` TargetKey `` | `` int64 `` | — | — |
| `` OutKey `` | `` int64 `` | out | — |

`` /Script/PCG.PCGMetadata:SetAttributesByKey ``

## `` PCGMetadata:SetPointAttributes ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` OutPoint `` | `` FPCGPoint `` | out, reference | — |

`` /Script/PCG.PCGMetadata:SetPointAttributes ``

## `` PCGMetadataAccessorHelpers:CopyPoint ``

Функции точки

Результат — `` void ``.

Категория — PCG.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPoint `` | `` FPCGPoint `` | out, reference, const | — |
| `` OutPoint `` | `` FPCGPoint `` | out | — |
| `` bCopyMetadata `` | `` bool `` | — | `` true `` |
| `` InMetadata `` | `` UPCGMetadata* `` | const | `` None `` |
| `` OutMetadata `` | `` UPCGMetadata* `` | — | `` None `` |

`` /Script/PCG.PCGMetadataAccessorHelpers:CopyPoint ``

## `` PCGMetadataAccessorHelpers:GetAttributeValue ``

Получает произвольное значение из атрибута в заданной точке. Тип значения должен совпадать с типом атрибута или поддерживать
преобразование из него.
@param Point Константная ссылка на точку, из которой извлекается атрибут.
@param Metadata Указатель на константные метаданные
@param AttributeName Имя атрибута, из которого извлекается значение
@param Value Универсальный контакт для получения считанного значения.
@return true, если операция чтения выполнена успешно; в противном случае — false.

Результат — `` bool ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` int32 `` | out, reference | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetAttributeValue ``

## `` PCGMetadataAccessorHelpers:GetAttributeValueByMetadataKey ``

Получает произвольное значение из атрибута с помощью заданного ключа записи метаданных. Тип значения должен совпадать с типом атрибута или поддерживать
преобразование из него.
@param Key Ключ запрашиваемой записи метаданных.
@param Metadata Указатель на константные метаданные
@param AttributeName Имя атрибута, из которого извлекается значение
@param Value Универсальный контакт для получения считанного значения.
@return true, если операция чтения выполнена успешно; в противном случае — false.

Результат — `` bool ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` Key `` | `` int64 `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` int32 `` | out, reference | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetAttributeValueByMetadataKey ``

## `` PCGMetadataAccessorHelpers:GetAttributeValueByMetadataKeyOnDomain ``

Получает произвольное значение из атрибута с помощью заданного ключа записи метаданных. Тип значения должен совпадать с типом атрибута или поддерживать
преобразование из него.
@param Key Ключ запрашиваемой записи метаданных.
@param Metadata Указатель на дескриптор константной области метаданных
@param AttributeName Имя атрибута, из которого извлекается значение
@param Value Универсальный контакт для получения считанного значения.
@return true, если операция чтения выполнена успешно; в противном случае — false.

Результат — `` bool ``.

Категория — PCG|MetadataDomain.

Флаги — Final, RequiredAPI, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MetadataDomain `` | `` FPCGMetadataDomainHandle `` | — | — |
| `` Key `` | `` int64 `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` int32 `` | out, reference | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetAttributeValueByMetadataKeyOnDomain ``

## `` PCGMetadataAccessorHelpers:GetBoolAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetBoolAttribute ``

## `` PCGMetadataAccessorHelpers:GetBoolAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | — | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetBoolAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:GetDataDomainID ``

В метаданных движка назначение этой функции не описано.

Результат — `` FPCGMetadataDomainID ``.

Категория — PCG|MetadataDomain.

Флаги — Final, Native, Static, Private, BlueprintCallable, BlueprintPure.

`` /Script/PCG.PCGMetadataAccessorHelpers:GetDataDomainID ``

## `` PCGMetadataAccessorHelpers:GetDefaultDomainID ``

В метаданных движка назначение этой функции не описано.

Результат — `` FPCGMetadataDomainID ``.

Категория — PCG|MetadataDomain.

Флаги — Final, Native, Static, Private, BlueprintCallable, BlueprintPure.

`` /Script/PCG.PCGMetadataAccessorHelpers:GetDefaultDomainID ``

## `` PCGMetadataAccessorHelpers:GetDoubleAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` double ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetDoubleAttribute ``

## `` PCGMetadataAccessorHelpers:GetDoubleAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` double ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | — | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetDoubleAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:GetElementsDomainID ``

В метаданных движка назначение этой функции не описано.

Результат — `` FPCGMetadataDomainID ``.

Категория — PCG|MetadataDomain.

Флаги — Final, Native, Static, Private, BlueprintCallable, BlueprintPure.

`` /Script/PCG.PCGMetadataAccessorHelpers:GetElementsDomainID ``

## `` PCGMetadataAccessorHelpers:GetFloatAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetFloatAttribute ``

## `` PCGMetadataAccessorHelpers:GetFloatAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | — | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetFloatAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:GetInteger32Attribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetInteger32Attribute ``

## `` PCGMetadataAccessorHelpers:GetInteger32AttributeByMetadataKey ``

Функции метаданных на основе идентификаторов

Результат — `` int32 ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | — | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetInteger32AttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:GetInteger64Attribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` int64 ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetInteger64Attribute ``

## `` PCGMetadataAccessorHelpers:GetInteger64AttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` int64 ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | — | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetInteger64AttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:GetNameAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetNameAttribute ``

## `` PCGMetadataAccessorHelpers:GetQuatAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` FQuat ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetQuatAttribute ``

## `` PCGMetadataAccessorHelpers:GetQuatAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` FQuat ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | — | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetQuatAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:GetRotatorAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRotator ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetRotatorAttribute ``

## `` PCGMetadataAccessorHelpers:GetRotatorAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRotator ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | — | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetRotatorAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:GetSoftClassPathAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` FSoftClassPath ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetSoftClassPathAttribute ``

## `` PCGMetadataAccessorHelpers:GetSoftClassPathAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` FSoftClassPath ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | — | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetSoftClassPathAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:GetSoftObjectPathAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` FSoftObjectPath ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetSoftObjectPathAttribute ``

## `` PCGMetadataAccessorHelpers:GetSoftObjectPathAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` FSoftObjectPath ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | — | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetSoftObjectPathAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:GetStringAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetStringAttribute ``

## `` PCGMetadataAccessorHelpers:GetStringAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | — | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetStringAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:GetTransformAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` FTransform ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetTransformAttribute ``

## `` PCGMetadataAccessorHelpers:GetTransformAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` FTransform ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | — | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetTransformAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:GetVector2Attribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector2D ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetVector2Attribute ``

## `` PCGMetadataAccessorHelpers:GetVector2AttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector2D ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | — | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetVector2AttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:GetVector4Attribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector4 ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetVector4Attribute ``

## `` PCGMetadataAccessorHelpers:GetVector4AttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector4 ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | — | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetVector4AttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:GetVectorAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetVectorAttribute ``

## `` PCGMetadataAccessorHelpers:GetVectorAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | — | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:GetVectorAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:HasAttributeSet ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:HasAttributeSet ``

## `` PCGMetadataAccessorHelpers:HasAttributeSetByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | — | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:HasAttributeSetByMetadataKey ``

## `` PCGMetadataAccessorHelpers:InitializeMetadata ``

Назначает ключ записи метаданных и копирует значения атрибутов, если они относятся к несвязанным метаданным. Примечание: нулевое значение ParentMetadata означает, что это то же самое, что и метаданные

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` ParentPoint `` | `` FPCGPoint `` | out, reference, const | — |
| `` ParentMetadata `` | `` UPCGMetadata* `` | const | `` None `` |

`` /Script/PCG.PCGMetadataAccessorHelpers:InitializeMetadata ``

## `` PCGMetadataAccessorHelpers:SetAttributeFromPropertyByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Object `` | `` UObject* `` | const | — |
| `` PropertyName `` | `` FName `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetAttributeFromPropertyByMetadataKey ``

## `` PCGMetadataAccessorHelpers:SetAttributeValue ``

Установить произвольное значение для атрибута в заданной точке. Значение должно быть того же типа, что и атрибут,
 или иметь возможность преобразования в него.
@param Point Ссылка на точку, для которой устанавливается атрибут.
@param Metadata Указатель на изменяемые метаданные
@param AttributeName Имя атрибута, для которого устанавливается значение
@param Value Универсальный контакт для хранения устанавливаемого значения.
@return true, если установка прошла успешно, в противном случае — false.

Результат — `` bool ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` Point `` | `` FPCGPoint `` | out, reference | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` int32 `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetAttributeValue ``

## `` PCGMetadataAccessorHelpers:SetAttributeValueByMetadataKey ``

Установить произвольное значение для атрибута, используя заданный ключ записи метаданных. Значение должно быть того же типа, что и атрибут,
 или иметь возможность преобразования в него.
@param Key Ключ записи метаданных для установки. Ключ можно изменить.
@param Metadata Указатель на изменяемые метаданные
@param AttributeName Имя атрибута, для которого устанавливается значение
@param Value Универсальный контакт для хранения устанавливаемого значения.
@return true, если установка прошла успешно, в противном случае — false.

Результат — `` bool ``.

Категория — PCG|Metadata.

Флаги — Final, RequiredAPI, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` Key `` | `` int64 `` | out, reference | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` int32 `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetAttributeValueByMetadataKey ``

## `` PCGMetadataAccessorHelpers:SetAttributeValueByMetadataKeyOnDomain ``

Установить произвольное значение для атрибута, используя заданный ключ записи метаданных. Значение должно быть того же типа, что и атрибут,
 или иметь возможность преобразования в него.
@param Key Ключ записи метаданных для установки. Ключ можно изменить.
@param MetadataDomain Указатель на дескриптор изменяемой области метаданных
@param AttributeName Имя атрибута, для которого устанавливается значение
@param Value Универсальный контакт для хранения устанавливаемого значения.
@return true, если установка прошла успешно, в противном случае — false.

Результат — `` bool ``.

Категория — PCG|MetadataDomain.

Флаги — Final, RequiredAPI, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MetadataDomain `` | `` FPCGMetadataDomainHandle `` | — | — |
| `` Key `` | `` int64 `` | out, reference | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` int32 `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetAttributeValueByMetadataKeyOnDomain ``

## `` PCGMetadataAccessorHelpers:SetBoolAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` bool `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetBoolAttribute ``

## `` PCGMetadataAccessorHelpers:SetBoolAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` bool `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetBoolAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:SetDoubleAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` double `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetDoubleAttribute ``

## `` PCGMetadataAccessorHelpers:SetDoubleAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` double `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetDoubleAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:SetFloatAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` float `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetFloatAttribute ``

## `` PCGMetadataAccessorHelpers:SetFloatAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` float `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetFloatAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:SetInteger32Attribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` int32 `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetInteger32Attribute ``

## `` PCGMetadataAccessorHelpers:SetInteger32AttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` int32 `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetInteger32AttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:SetInteger64Attribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` int64 `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetInteger64Attribute ``

## `` PCGMetadataAccessorHelpers:SetInteger64AttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` int64 `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetInteger64AttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:SetNameAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FName `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetNameAttribute ``

## `` PCGMetadataAccessorHelpers:SetQuatAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FQuat `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetQuatAttribute ``

## `` PCGMetadataAccessorHelpers:SetQuatAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FQuat `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetQuatAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:SetRotatorAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FRotator `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetRotatorAttribute ``

## `` PCGMetadataAccessorHelpers:SetRotatorAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FRotator `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetRotatorAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:SetSoftClassPathAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FSoftClassPath `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetSoftClassPathAttribute ``

## `` PCGMetadataAccessorHelpers:SetSoftClassPathAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FSoftClassPath `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetSoftClassPathAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:SetSoftObjectPathAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FSoftObjectPath `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetSoftObjectPathAttribute ``

## `` PCGMetadataAccessorHelpers:SetSoftObjectPathAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FSoftObjectPath `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetSoftObjectPathAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:SetStringAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FString `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetStringAttribute ``

## `` PCGMetadataAccessorHelpers:SetStringAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FString `` | — | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetStringAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:SetTransformAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FTransform `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetTransformAttribute ``

## `` PCGMetadataAccessorHelpers:SetTransformAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FTransform `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetTransformAttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:SetVector2Attribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FVector2D `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetVector2Attribute ``

## `` PCGMetadataAccessorHelpers:SetVector2AttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FVector2D `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetVector2AttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:SetVector4Attribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FVector4 `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetVector4Attribute ``

## `` PCGMetadataAccessorHelpers:SetVector4AttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FVector4 `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetVector4AttributeByMetadataKey ``

## `` PCGMetadataAccessorHelpers:SetVectorAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Point `` | `` FPCGPoint `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FVector `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetVectorAttribute ``

## `` PCGMetadataAccessorHelpers:SetVectorAttributeByMetadataKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|Metadata.

Флаги — Final, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` int64 `` | out, reference | — |
| `` Metadata `` | `` UPCGMetadata* `` | — | — |
| `` AttributeName `` | `` FName `` | — | — |
| `` Value `` | `` FVector `` | out, reference, const | — |

`` /Script/PCG.PCGMetadataAccessorHelpers:SetVectorAttributeByMetadataKey ``

## `` PCGMetadataArrayOperationSettings:GetNumOperands ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Флаги — Final, Native, Public, Const.

`` /Script/PCG.PCGMetadataArrayOperationSettings:GetNumOperands ``

## `` PCGMetadataArrayOperationSettings:IsInputSource2Visible ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Public, EditorOnly, Const.

`` /Script/PCG.PCGMetadataArrayOperationSettings:IsInputSource2Visible ``

## `` PCGMetadataArrayOperationSettings:IsInputSource3Visible ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Public, EditorOnly, Const.

`` /Script/PCG.PCGMetadataArrayOperationSettings:IsInputSource3Visible ``

## `` PCGMetadataDomainLibrary:CreateAttributeFromValue ``

Создать атрибут типа, заданного значением DefaultValue.
@param Domain Дескриптор области метаданных для создания в ней атрибута
@param AttributeName Имя атрибута
@param DefaultValue Значение атрибута по умолчанию, также определяющее его базовый тип
@param bAllowsInterpolation Можно ли интерполировать атрибут
@return True, если создание выполнено успешно.

Результат — `` bool ``.

Категория — PCG|MetadataDomain.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Domain `` | `` FPCGMetadataDomainHandle `` | out, reference, const | — |
| `` AttributeName `` | `` FName `` | const | — |
| `` DefaultValue `` | `` int32 `` | out, reference, const | — |
| `` bAllowsInterpolation `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGMetadataDomainLibrary:CreateAttributeFromValue ``

## `` PCGMetadataSettingsBase:GetOutputDataFromPinOptions ``

Вернуть список всех входных контактов

Результат — `` TArray<FName> ``.

Флаги — Final, RequiredAPI, Native, Protected, Const.

`` /Script/PCG.PCGMetadataSettingsBase:GetOutputDataFromPinOptions ``

## `` PCGMetadataStringOpSettings:HasSearchCase ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Private, EditorOnly, Const.

`` /Script/PCG.PCGMetadataStringOpSettings:HasSearchCase ``

## `` PCGMetadataStringOpSettings:HasThreeOperands ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Private, Const.

`` /Script/PCG.PCGMetadataStringOpSettings:HasThreeOperands ``

## `` PCGMetadataStringOpSettings:HasTwoOperands ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Private, Const.

`` /Script/PCG.PCGMetadataStringOpSettings:HasTwoOperands ``

## `` PCGMetadataStringOpSettings:OutputsBool ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Private, Const.

`` /Script/PCG.PCGMetadataStringOpSettings:OutputsBool ``

## `` PCGNode:AddEdgeTo ``

Добавляет ребро в ответственном графе в целевой заданный узел.

Результат — `` UPCGNode* ``.

Категория — Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromPinLabel `` | `` FName `` | — | — |
| `` To `` | `` UPCGNode* `` | — | — |
| `` ToPinLabel `` | `` FName `` | — | — |

`` /Script/PCG.PCGNode:AddEdgeTo ``

## `` PCGNode:GetGraph ``

Возвращает граф-владелец

Результат — `` UPCGGraph* ``.

Категория — Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGNode:GetGraph ``

## `` PCGNode:GetNodePosition ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, EditorOnly, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutPositionX `` | `` int32 `` | out | — |
| `` OutPositionY `` | `` int32 `` | out | — |

`` /Script/PCG.PCGNode:GetNodePosition ``

## `` PCGNode:GetSettings ``

Возвращает настройки, которые содержит этот узел (напрямую или через экземпляр)

Результат — `` UPCGSettings* ``.

Категория — Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGNode:GetSettings ``

## `` PCGNode:RemoveEdgeTo ``

Удаляет ребро, источником которого является этот узел

Результат — `` bool ``.

Категория — Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromPinLable `` | `` FName `` | — | — |
| `` To `` | `` UPCGNode* `` | — | — |
| `` ToPinLabel `` | `` FName `` | — | — |

`` /Script/PCG.PCGNode:RemoveEdgeTo ``

## `` PCGNode:SetNodePosition ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPositionX `` | `` int32 `` | — | — |
| `` InPositionY `` | `` int32 `` | — | — |

`` /Script/PCG.PCGNode:SetNodePosition ``

## `` PCGOctreeQueries:GetClosestPoint ``

Получить ближайшую точку к заданной позиции в пределах расстояния поиска. Если для bInDiscardCenter установлено значение true, то будут отклонены все точки, которые находятся точно в центре.

Результат — `` void ``.

Категория — PointData.

Флаги — Final, Native, Static, Private, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointData `` | `` UPCGPointData* `` | const | — |
| `` InCenter `` | `` FVector `` | out, reference, const | — |
| `` bInDiscardCenter `` | `` bool `` | const | — |
| `` bOutFound `` | `` bool `` | out | — |
| `` OutPoint `` | `` FPCGPoint `` | out | — |
| `` InSearchDistance `` | `` double `` | const | `` 20000.000000 `` |

`` /Script/PCG.PCGOctreeQueries:GetClosestPoint ``

## `` PCGOctreeQueries:GetClosestPointFromOtherPoint ``

Получить ближайшую точку к заданной точке в пределах расстояния поиска. Ссылка на точку выполняется по её индексу в данных точки.

Результат — `` void ``.

Категория — PointData.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointData `` | `` UPCGPointData* `` | const | — |
| `` InPointIndex `` | `` int32 `` | const | — |
| `` bOutFound `` | `` bool `` | out | — |
| `` OutPoint `` | `` FPCGPoint `` | out | — |
| `` InSearchDistance `` | `` double `` | const | `` 20000.000000 `` |

`` /Script/PCG.PCGOctreeQueries:GetClosestPointFromOtherPoint ``

## `` PCGOctreeQueries:GetFarthestPoint ``

Получить самую удалённую точку от заданной позиции в пределах расстояния поиска.

Результат — `` void ``.

Категория — PointData.

Флаги — Final, Native, Static, Private, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointData `` | `` UPCGPointData* `` | const | — |
| `` InCenter `` | `` FVector `` | out, reference, const | — |
| `` bOutFound `` | `` bool `` | out | — |
| `` OutPoint `` | `` FPCGPoint `` | out | — |
| `` InSearchDistance `` | `` double `` | const | `` 20000.000000 `` |

`` /Script/PCG.PCGOctreeQueries:GetFarthestPoint ``

## `` PCGOctreeQueries:GetFarthestPointFromOtherPoint ``

Получить самую удалённую точку от заданной точки в пределах расстояния поиска. Ссылка на точку выполняется по её индексу в данных точки.

Результат — `` void ``.

Категория — PointData.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointData `` | `` UPCGPointData* `` | const | — |
| `` InPointIndex `` | `` int32 `` | const | — |
| `` bOutFound `` | `` bool `` | out | — |
| `` OutPoint `` | `` FPCGPoint `` | out | — |
| `` InSearchDistance `` | `` double `` | const | `` 20000.000000 `` |

`` /Script/PCG.PCGOctreeQueries:GetFarthestPointFromOtherPoint ``

## `` PCGOctreeQueries:GetPointsInsideBounds ``

Запрос к внутреннему октадереву для возврата всех точек, находящихся в определённых границах.

Результат — `` TArray<FPCGPoint> ``.

Категория — PointData.

Флаги — Final, Native, Static, Private, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointData `` | `` UPCGPointData* `` | const | — |
| `` InBounds `` | `` FBox `` | out, reference, const | — |

`` /Script/PCG.PCGOctreeQueries:GetPointsInsideBounds ``

## `` PCGOctreeQueries:GetPointsInsideSphere ``

Запрос к внутреннему октадереву для возврата всех точек, находящихся в определённой сфере.

Результат — `` TArray<FPCGPoint> ``.

Категория — PointData.

Флаги — Final, Native, Static, Private, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPointData `` | `` UPCGPointData* `` | const | — |
| `` InCenter `` | `` FVector `` | out, reference, const | — |
| `` InRadius `` | `` double `` | const | — |

`` /Script/PCG.PCGOctreeQueries:GetPointsInsideSphere ``

## `` PCGOnGenerateGraphAsyncCompleted__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Status `` | `` EPCGGenerationStatus `` | — | — |

`` /Script/PCG.PCGOnGenerateGraphAsyncCompleted__DelegateSignature ``

## `` PCGParamData:FindMetadataKey ``

Возвращает запись для заданного названия

Результат — `` int64 ``.

Категория — Params.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | out, reference, const | — |

`` /Script/PCG.PCGParamData:FindMetadataKey ``

## `` PCGParamData:FindOrAddMetadataKey ``

Возвращает запись для заданного названия, если она ещё не добавлена

Результат — `` int64 ``.

Категория — Params.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | out, reference, const | — |

`` /Script/PCG.PCGParamData:FindOrAddMetadataKey ``

## `` PCGParamData:K2_FilterParamsByKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGParamData* ``.

Категория — Params.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InKey `` | `` int64 `` | — | — |

`` /Script/PCG.PCGParamData:K2_FilterParamsByKey ``

## `` PCGParamData:K2_FilterParamsByName ``

Создаёт новые параметры, содержащие только заданный ключ (заданное название)

Результат — `` UPCGParamData* ``.

Категория — Params.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | out, reference, const | — |

`` /Script/PCG.PCGParamData:K2_FilterParamsByName ``

## `` PCGPartitionActor:BP_GetPCGGridSize ``

В метаданных движка назначение этой функции не описано.

Результат — `` int64 ``.

Категория — PCG.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGPartitionActor:BP_GetPCGGridSize ``

## `` PCGPartitionActor:GetLocalComponent ``

TODO: сделать эту функцию доступной только в редакторе; в среде выполнения следует хранить только ассоциативный массив,
связывающий компоненты с границами/областями, и, желательно, предварительно рассчитывать пересечение, так что это упростит оригинальный актор или позволит вообще исключить его из версии игры.

Результат — `` UPCGComponent* ``.

Категория — PCG|PartitionActor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OriginalComponent `` | `` UPCGComponent* `` | const | — |

`` /Script/PCG.PCGPartitionActor:GetLocalComponent ``

## `` PCGPartitionActor:GetOriginalComponent ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGComponent* ``.

Категория — PCG|PartitionActor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LocalComponent `` | `` UPCGComponent* `` | const | — |

`` /Script/PCG.PCGPartitionActor:GetOriginalComponent ``

## `` PCGPin:GetTooltip ``

В метаданных движка назначение этой функции не описано.

Результат — `` FText ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGPin:GetTooltip ``

## `` PCGPin:IsConnected ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGPin:IsConnected ``

## `` PCGPin:IsOutputPin ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGPin:IsOutputPin ``

## `` PCGPin:SetTooltip ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTooltip `` | `` FText `` | out, reference, const | — |

`` /Script/PCG.PCGPin:SetTooltip ``

## `` PCGPinPropertiesBlueprintHelpers:AllowsMultipleConnections ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|PinProperties.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PinProperties `` | `` FPCGPinProperties `` | out, reference, const | — |

`` /Script/PCG.PCGPinPropertiesBlueprintHelpers:AllowsMultipleConnections ``

## `` PCGPinPropertiesBlueprintHelpers:IsAdvancedPin ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|PinProperties.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PinProperties `` | `` FPCGPinProperties `` | out, reference, const | — |

`` /Script/PCG.PCGPinPropertiesBlueprintHelpers:IsAdvancedPin ``

## `` PCGPinPropertiesBlueprintHelpers:IsNormalPin ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|PinProperties.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PinProperties `` | `` FPCGPinProperties `` | out, reference, const | — |

`` /Script/PCG.PCGPinPropertiesBlueprintHelpers:IsNormalPin ``

## `` PCGPinPropertiesBlueprintHelpers:IsRequiredPin ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PCG|PinProperties.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PinProperties `` | `` FPCGPinProperties `` | out, reference, const | — |

`` /Script/PCG.PCGPinPropertiesBlueprintHelpers:IsRequiredPin ``

## `` PCGPinPropertiesBlueprintHelpers:SetAdvancedPin ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|PinProperties.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PinProperties `` | `` FPCGPinProperties `` | out, reference | — |

`` /Script/PCG.PCGPinPropertiesBlueprintHelpers:SetAdvancedPin ``

## `` PCGPinPropertiesBlueprintHelpers:SetAllowMultipleConnections ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|PinProperties.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PinProperties `` | `` FPCGPinProperties `` | out, reference | — |
| `` bAllowMultipleConnections `` | `` bool `` | — | — |

`` /Script/PCG.PCGPinPropertiesBlueprintHelpers:SetAllowMultipleConnections ``

## `` PCGPinPropertiesBlueprintHelpers:SetNormalPin ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|PinProperties.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PinProperties `` | `` FPCGPinProperties `` | out, reference | — |

`` /Script/PCG.PCGPinPropertiesBlueprintHelpers:SetNormalPin ``

## `` PCGPinPropertiesBlueprintHelpers:SetRequiredPin ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PCG|PinProperties.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PinProperties `` | `` FPCGPinProperties `` | out, reference | — |

`` /Script/PCG.PCGPinPropertiesBlueprintHelpers:SetRequiredPin ``

## `` PCGPlatformSwitchSettings:GetPlatformOptions ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Флаги — Final, Native, Protected, EditorOnly, Const.

`` /Script/PCG.PCGPlatformSwitchSettings:GetPlatformOptions ``

## `` PCGPointData:GetPoint ``

В метаданных движка назначение этой функции не описано.

Результат — `` FPCGPoint ``.

Категория — SpatialData.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | — | — |

`` /Script/PCG.PCGPointData:GetPoint ``

## `` PCGPointData:GetPoints ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FPCGPoint> ``.

Категория — SpatialData.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGPointData:GetPoints ``

## `` PCGPointData:GetPointsCopy ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FPCGPoint> ``.

Категория — SpatialData.

Флаги — Final, Native, Public, BlueprintCallable, Const.

`` /Script/PCG.PCGPointData:GetPointsCopy ``

## `` PCGPointData:SetPoints ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — SpatialData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPoints `` | `` TArray<FPCGPoint> `` | out, reference, const | — |

`` /Script/PCG.PCGPointData:SetPoints ``

## `` PCGPointMatchAndSetSettings:SetMatchAndSetType ``

Пересоздаёт экземпляр сопоставления и установки, сохранённый в этом объекте настроек, если это необходимо.

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMatchAndSetType `` | `` TSubclassOf<UPCGMatchAndSetBase> `` | — | — |

`` /Script/PCG.PCGPointMatchAndSetSettings:SetMatchAndSetType ``

## `` PCGPolyLineData:GetAlphaAtDistance ``

Получить значение [0,1], показывающим расстояние точки до конца линии. Сегменты на линии представляют собой интервалы одинакового размера.
Например, при наличии трёх сегментов каждый из них составит 0,333… от общего интервала.

Результат — `` float ``.

Категория — PolylineData.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SegmentIndex `` | `` int32 `` | — | — |
| `` Distance `` | `` double `` | — | — |

`` /Script/PCG.PCGPolyLineData:GetAlphaAtDistance ``

## `` PCGPolyLineData:GetCurvatureAtDistance ``

Получить кривизну на расстоянии вдоль линии.

Результат — `` double ``.

Категория — PolylineData.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SegmentIndex `` | `` int32 `` | — | — |
| `` Distance `` | `` double `` | — | — |

`` /Script/PCG.PCGPolyLineData:GetCurvatureAtDistance ``

## `` PCGPolyLineData:GetDistanceAtSegmentStart ``

Получить суммарное расстояние вдоль линии до начала сегмента.

Результат — `` double ``.

Категория — PolylineData.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SegmentIndex `` | `` int32 `` | — | — |

`` /Script/PCG.PCGPolyLineData:GetDistanceAtSegmentStart ``

## `` PCGPolyLineData:GetInputKeyAtAlpha ``

Получить ключ ввода из нормализованного расстояния [0, 1] по всей полилинии.

Результат — `` float ``.

Категория — PolylineData.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Alpha `` | `` float `` | — | — |

`` /Script/PCG.PCGPolyLineData:GetInputKeyAtAlpha ``

## `` PCGPolyLineData:GetInputKeyAtDistance ``

Получить ключ ввода на расстоянии вдоль линии. InputKey — это число с плавающей запятой в диапазоне [0, N], где N — количество контрольных точек. Каждый диапазон [i, i+1] представляет интерполяцию от 0 до 1 в сегменте сплайна i.

Результат — `` float ``.

Категория — PolylineData.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SegmentIndex `` | `` int32 `` | — | — |
| `` Distance `` | `` double `` | — | — |

`` /Script/PCG.PCGPolyLineData:GetInputKeyAtDistance ``

## `` PCGPolyLineData:GetLength ``

Получить общую длину линии.

Результат — `` double ``.

Категория — PolylineData.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGPolyLineData:GetLength ``

## `` PCGPolyLineData:GetLocationAtAlpha ``

Получить местоположение точки на нормализованном диапазоне [0, 1] по всей полилинии.

Результат — `` FVector ``.

Категория — PolylineData.

Флаги — Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Alpha `` | `` float `` | — | — |

`` /Script/PCG.PCGPolyLineData:GetLocationAtAlpha ``

## `` PCGPolyLineData:GetLocationAtDistance ``

Получить расположение на расстоянии вдоль линии.

Результат — `` FVector ``.

Категория — PolylineData.

Флаги — Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SegmentIndex `` | `` int32 `` | — | — |
| `` Distance `` | `` double `` | — | — |
| `` bWorldSpace `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGPolyLineData:GetLocationAtDistance ``

## `` PCGPolyLineData:GetNumSegments ``

Получить количество экземпляров в этой линии. Если линии закрыта, это будет тот же размер, что и для количества контрольных точек в линии.

Результат — `` int32 ``.

Категория — PolylineData.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGPolyLineData:GetNumSegments ``

## `` PCGPolyLineData:GetNumVertices ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — PolylineData.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGPolyLineData:GetNumVertices ``

## `` PCGPolyLineData:GetSegmentLength ``

Получить длину конкретного сегмента линии.

Результат — `` double ``.

Категория — PolylineData.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SegmentIndex `` | `` int32 `` | — | — |

`` /Script/PCG.PCGPolyLineData:GetSegmentLength ``

## `` PCGPolyLineData:GetTangentsAtSegmentStart ``

Получить прибытие и оставить касательные контрольной точки по её индексу сегмента.

Результат — `` void ``.

Категория — PolylineData.

Флаги — RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SegmentIndex `` | `` int32 `` | — | — |
| `` OutArriveTangent `` | `` FVector `` | out | — |
| `` OutLeaveTangent `` | `` FVector `` | out | — |

`` /Script/PCG.PCGPolyLineData:GetTangentsAtSegmentStart ``

## `` PCGPolyLineData:GetTransform ``

Получить преобразование мирового пространства для всей линии.

Результат — `` FTransform ``.

Категория — PolylineData.

Флаги — Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGPolyLineData:GetTransform ``

## `` PCGPolyLineData:GetTransformAtAlpha ``

Получить полное преобразование в нормализованном диапазоне [0, 1] по всей полилинии.

Результат — `` FTransform ``.

Категория — PolylineData.

Флаги — Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Alpha `` | `` float `` | — | — |

`` /Script/PCG.PCGPolyLineData:GetTransformAtAlpha ``

## `` PCGPolyLineData:IsClosed ``

True, если линия представляет собой замкнутый цикл.

Результат — `` bool ``.

Категория — PolylineData.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGPolyLineData:IsClosed ``

## `` PCGPolyLineData:K2_GetTransformAtDistance ``

Получить расположение на расстоянии вдоль линии.

Результат — `` FTransform ``.

Категория — PolylineData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SegmentIndex `` | `` int32 `` | — | — |
| `` Distance `` | `` double `` | — | — |
| `` OutBounds `` | `` FBox `` | out, reference | — |
| `` bWorldSpace `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGPolyLineData:K2_GetTransformAtDistance ``

## `` PCGPolyLineData:WriteMetadataToPoint ``

Эта функция должна вызываться в функции точки Sample/Project, но также её можно вызвать при выполнении семплинга вручную.
Это нужно для каждого дочернего класса для записи метаданных с помощью InputKey, чтобы сделать возможной интерполяцию.

Результат — `` void ``.

Категория — PolylineData.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InputKey `` | `` float `` | — | — |
| `` OutPoint `` | `` FPCGPoint `` | out | — |
| `` OutMetadata `` | `` UPCGMetadata* `` | — | — |

`` /Script/PCG.PCGPolyLineData:WriteMetadataToPoint ``

## `` PCGProceduralISMComponent:ClearInstances ``

Очистить все экземпляры, отрисованные данным компонентом.

Результат — `` void ``.

Категория — Components|PCGProceduralISMC.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/PCG.PCGProceduralISMComponent:ClearInstances ``

## `` PCGProceduralISMComponent:GetBounds ``

Получить границы в координатах мира для всех экземпляров этого компонента.

Результат — `` void ``.

Категория — Components|PCGProceduralISMC.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutWorldBounds `` | `` FBox `` | out | — |

`` /Script/PCG.PCGProceduralISMComponent:GetBounds ``

## `` PCGProceduralISMComponent:GetCullDistances ``

Получает дистанции начала затухания и завершения исключения для этого компонента.

Результат — `` void ``.

Категория — Components|PCGProceduralISMC.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutStartCullDistance `` | `` int32 `` | out | — |
| `` OutEndCullDistance `` | `` int32 `` | out | — |

`` /Script/PCG.PCGProceduralISMComponent:GetCullDistances ``

## `` PCGProceduralISMComponent:GetMinDrawDistance ``

Получает минимальное расстояние, с которого начнётся отрисовка экземпляров для этого компонента.

Результат — `` void ``.

Категория — Components|PCGProceduralISMC.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutMinDrawDistance `` | `` int32 `` | out | — |

`` /Script/PCG.PCGProceduralISMComponent:GetMinDrawDistance ``

## `` PCGProceduralISMComponent:GetNumCustomDataFloats ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Components|PCGProceduralISMC.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGProceduralISMComponent:GetNumCustomDataFloats ``

## `` PCGProceduralISMComponent:GetNumInstances ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Components|PCGProceduralISMC.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGProceduralISMComponent:GetNumInstances ``

## `` PCGProceduralISMComponent:SetBounds ``

Устанавливает границы в координатах мира для всех экземпляров этого компонента (границы не вычисляются автоматически из экземпляров и требуют установки с помощью этой функции).

Результат — `` void ``.

Категория — Components|PCGProceduralISMC.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorldBounds `` | `` FBox `` | out, reference, const | — |

`` /Script/PCG.PCGProceduralISMComponent:SetBounds ``

## `` PCGProceduralISMComponent:SetCullDistances ``

Задаёт дистанции начала затухания и завершения исключения для этого компонента.

Результат — `` void ``.

Категория — Components|PCGProceduralISMC.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStartCullDistance `` | `` int32 `` | — | — |
| `` InEndCullDistance `` | `` int32 `` | — | — |

`` /Script/PCG.PCGProceduralISMComponent:SetCullDistances ``

## `` PCGProceduralISMComponent:SetLocalBounds ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Components|PCGProceduralISMC.

Флаги — Final, Native, Protected, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorldBounds `` | `` FBox `` | out, reference, const | — |

`` /Script/PCG.PCGProceduralISMComponent:SetLocalBounds ``

## `` PCGProceduralISMComponent:SetMinDrawDistance ``

Задаёт минимальное расстояние, с которого начнётся отрисовка экземпляров для этого компонента.

Результат — `` void ``.

Категория — Components|PCGProceduralISMC.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMinDrawDistance `` | `` int32 `` | — | — |

`` /Script/PCG.PCGProceduralISMComponent:SetMinDrawDistance ``

## `` PCGProceduralISMComponent:SetNumCustomDataFloats ``

Обновить количество записей пользовательских данных на экземпляр.

Результат — `` void ``.

Категория — Components|PCGProceduralISMC.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNumCustomDataFloats `` | `` int32 `` | — | — |

`` /Script/PCG.PCGProceduralISMComponent:SetNumCustomDataFloats ``

## `` PCGProceduralISMComponent:SetNumInstances ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Components|PCGProceduralISMC.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNumInstances `` | `` int32 `` | — | — |

`` /Script/PCG.PCGProceduralISMComponent:SetNumInstances ``

## `` PCGRenderTargetData:Initialize ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RenderTarget.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRenderTarget `` | `` UTextureRenderTarget2D* `` | — | — |
| `` InTransform `` | `` FTransform `` | out, reference, const | — |
| `` bInSkipReadbackToCPU `` | `` bool `` | — | — |
| `` bInTakeOwnershipOfRenderTarget `` | `` bool `` | — | — |

`` /Script/PCG.PCGRenderTargetData:Initialize ``

## `` PCGRenderTargetData:K2_Initialize ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RenderTarget.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRenderTarget `` | `` UTextureRenderTarget2D* `` | — | — |
| `` InTransform `` | `` FTransform `` | out, reference, const | — |
| `` bInReadbackToCPU `` | `` bool `` | — | — |
| `` bInTakeOwnershipOfRenderTarget `` | `` bool `` | — | `` false `` |

`` /Script/PCG.PCGRenderTargetData:K2_Initialize ``

## `` PCGSchedulingPolicyDistanceAndDirection:GetDistanceWeight_DEPRECATED ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — RuntimeGeneration|Scheduling Policy Parameters.

Флаги — Final, Native, Private, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGSchedulingPolicyDistanceAndDirection:GetDistanceWeight_DEPRECATED ``

## `` PCGSchedulingPolicyDistanceAndDirection:SetDistanceWeight_DEPRECATED ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — RuntimeGeneration|Scheduling Policy Parameters.

Флаги — Final, Native, Private, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` float `` | — | — |

`` /Script/PCG.PCGSchedulingPolicyDistanceAndDirection:SetDistanceWeight_DEPRECATED ``

## `` PCGSettings:BP_GetTypeUnionOfIncidentEdges ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Settings|DynamicPins.

Флаги — Final, Native, Protected, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PinLabel `` | `` FName `` | out, reference, const | — |

`` /Script/PCG.PCGSettings:BP_GetTypeUnionOfIncidentEdges ``

## `` PCGSettings:CanUseExecutionDependencyPinForCulling ``

Возвращает значение, указывающее, можно или нет сконфигурировать контакт зависимости от выполнения, который нужно использовать для исключения.

Результат — `` bool ``.

Флаги — Final, Native, Public, EditorOnly, Const.

`` /Script/PCG.PCGSettings:CanUseExecutionDependencyPinForCulling ``

## `` PCGSettings:DisplayExecuteOnGPUSettingCondition ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Private, EditorOnly, Const.

`` /Script/PCG.PCGSettings:DisplayExecuteOnGPUSettingCondition ``

## `` PCGSettings:GetTypeUnionIDOfIncidentEdges ``

Побитовое объединение допустимых типов для каждого входящего ребра контакта. Возвращает None, если нет общих битов или нет рёбер.

Результат — `` FPCGDataTypeIdentifier ``.

Категория — Settings|DynamicPins.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PinLabel `` | `` FName `` | out, reference, const | — |

`` /Script/PCG.PCGSettings:GetTypeUnionIDOfIncidentEdges ``

## `` PCGSettings:UseSeed ``

По умолчанию настройки не используют начальное значение. Переопределите этот параметр в подклассе настроек, чтобы включить использование начального значения. UFUNCTION, которая используется EditCondition.

Результат — `` bool ``.

Флаги — Native, Public, Const.

`` /Script/PCG.PCGSettings:UseSeed ``

## `` PCGSettingsHelpers:GetCommonlyUsedProperties ``

Возвращает список переопределяемых свойств из класса настроек.

Результат — `` TArray<FPCGSettingsPropertyDefinition> ``.

Категория — Node.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettingsClass `` | `` TSubclassOf<UPCGSettings> `` | — | — |

`` /Script/PCG.PCGSettingsHelpers:GetCommonlyUsedProperties ``

## `` PCGSettingsInterface:CanBeDisabled ``

Можно или нет отключить этот элемент.

Результат — `` bool ``.

Флаги — Native, Public, Const.

`` /Script/PCG.PCGSettingsInterface:CanBeDisabled ``

## `` PCGShaderFeatureLevelSwitchSettings:GetRHIFeatureLevelOptions ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Флаги — Final, Native, Protected, EditorOnly, Const.

`` /Script/PCG.PCGShaderFeatureLevelSwitchSettings:GetRHIFeatureLevelOptions ``

## `` PCGSkinnedMeshInstanceDataPackerBase:AddTypeToPacking ``

Интерпретирует Metadata TypeId и увеличивает OutPackedCustomData.NumCustomDataFloats соответствующим образом. Возвращает false, если тип не удаётся интерпретировать.

Результат — `` bool ``.

Категория — InstancePacking.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TypeId `` | `` int32 `` | — | — |
| `` OutPackedCustomData `` | `` FPCGSkinnedMeshPackedCustomData `` | out | — |

`` /Script/PCG.PCGSkinnedMeshInstanceDataPackerBase:AddTypeToPacking ``

## `` PCGSkinnedMeshInstanceDataPackerBase:PackCustomDataFromAttributes ``

Построить PackedCustomData, обрабатывая каждый атрибут последовательно для каждой точки в InstanceList

Результат — `` void ``.

Категория — InstancePacking.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InstanceList `` | `` FPCGSkinnedMeshInstanceList `` | out, reference, const | — |
| `` Metadata `` | `` UPCGMetadata* `` | const | — |
| `` AttributeNames `` | `` TArray<FName> `` | out, reference, const | — |
| `` OutPackedCustomData `` | `` FPCGSkinnedMeshPackedCustomData `` | out | — |

`` /Script/PCG.PCGSkinnedMeshInstanceDataPackerBase:PackCustomDataFromAttributes ``

## `` PCGSkinnedMeshInstanceDataPackerBase:PackInstances ``

Определяет стратегию для настраиваемой упаковки данных с плавающей запятой

Результат — `` void ``.

Категория — InstancePacking.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FPCGContext `` | out | — |
| `` InSpatialData `` | `` UPCGSpatialData* `` | const | — |
| `` InstanceList `` | `` FPCGSkinnedMeshInstanceList `` | out, reference, const | — |
| `` OutPackedCustomData `` | `` FPCGSkinnedMeshPackedCustomData `` | out | — |

`` /Script/PCG.PCGSkinnedMeshInstanceDataPackerBase:PackInstances ``

## `` PCGSkinnedMeshSpawnerSettings:SetInstancePackerType ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InInstancePackerType `` | `` TSubclassOf<UPCGSkinnedMeshInstanceDataPackerBase> `` | — | — |

`` /Script/PCG.PCGSkinnedMeshSpawnerSettings:SetInstancePackerType ``

## `` PCGSpatialData:CreateEmptyMetadata ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGMetadata* ``.

Категория — Metadata.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/PCG.PCGSpatialData:CreateEmptyMetadata ``

## `` PCGSpatialData:GetBounds ``

Полностью возвращает границы (включая уменьшение плотности) данных

Результат — `` FBox ``.

Категория — SpatialData.

Флаги — Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGSpatialData:GetBounds ``

## `` PCGSpatialData:GetDensityAtPosition ``

Вычисляет плотность в указанном расположении

Результат — `` float ``.

Категория — Distribution.

Флаги — RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPosition `` | `` FVector `` | out, reference, const | — |

`` /Script/PCG.PCGSpatialData:GetDensityAtPosition ``

## `` PCGSpatialData:GetDimension ``

Возвращает измерение типа данных, которое никак не связано с измерением его точек

Результат — `` int32 ``.

Категория — SpatialData.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGSpatialData:GetDimension ``

## `` PCGSpatialData:GetNormal ``

Возвращает ожидаемую нормаль данных (для поверхностей) или возможную ось проекции (для объёмов)

Результат — `` FVector ``.

Категория — SpatialData.

Флаги — Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGSpatialData:GetNormal ``

## `` PCGSpatialData:GetStrictBounds ``

Возвращает границы, где плотность всегда равна 1

Результат — `` FBox ``.

Категория — SpatialData.

Флаги — Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGSpatialData:GetStrictBounds ``

## `` PCGSpatialData:HasNonTrivialTransform ``

Возвращает значение true, если данные имеют нестандартное преобразование

Результат — `` bool ``.

Категория — SpatialData.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGSpatialData:HasNonTrivialTransform ``

## `` PCGSpatialData:InitializeFromData ``

Вместо этого предпочтительнее использовать InitializeFromDataWithParams. Обратите внимание, что InMetadataParentOverride устарел со стороны кода и больше не должен использоваться.

Результат — `` void ``.

Категория — SpatialData.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSource `` | `` UPCGSpatialData* `` | const | — |
| `` InMetadataParentOverride `` | `` UPCGMetadata* `` | const | `` None `` |
| `` bInheritMetadata `` | `` bool `` | — | `` true `` |
| `` bInheritAttributes `` | `` bool `` | — | `` true `` |

`` /Script/PCG.PCGSpatialData:InitializeFromData ``

## `` PCGSpatialData:InitializeFromDataWithParams ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — SpatialData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParams `` | `` FPCGInitializeFromDataParams `` | out, reference, const | — |

`` /Script/PCG.PCGSpatialData:InitializeFromDataWithParams ``

## `` PCGSpatialData:K2_IntersectWith ``

Возвращает специализированные данные для пересечения с другими данными

Результат — `` UPCGIntersectionData* ``.

Категория — SpatialData.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOther `` | `` UPCGSpatialData* `` | const | — |

`` /Script/PCG.PCGSpatialData:K2_IntersectWith ``

## `` PCGSpatialData:K2_ProjectOn ``

Возвращает специализированные данные для проецирования на другие данные такого же или большего размера. Возвращает копию этих данных, если проецирование выполнить не удалось.

Результат — `` UPCGSpatialData* ``.

Категория — SpatialData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOther `` | `` UPCGSpatialData* `` | const | — |
| `` InParams `` | `` FPCGProjectionParams `` | out, reference, const | `` () `` |

`` /Script/PCG.PCGSpatialData:K2_ProjectOn ``

## `` PCGSpatialData:K2_ProjectPoint ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — SpatialData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTransform `` | `` FTransform `` | out, reference, const | — |
| `` InBounds `` | `` FBox `` | out, reference, const | — |
| `` InParams `` | `` FPCGProjectionParams `` | out, reference, const | — |
| `` OutPoint `` | `` FPCGPoint `` | out | — |
| `` OutMetadata `` | `` UPCGMetadata* `` | — | — |

`` /Script/PCG.PCGSpatialData:K2_ProjectPoint ``

## `` PCGSpatialData:K2_SamplePoint ``

Взять образцы вращения, масштаба и других атрибутов из этих данных на месте запроса. Возвращает значение true, если местоположение и границы преобразования совпадают с этими данными.

Результат — `` bool ``.

Категория — SpatialData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Transform `` | `` FTransform `` | out, reference, const | — |
| `` Bounds `` | `` FBox `` | out, reference, const | — |
| `` OutPoint `` | `` FPCGPoint `` | out | — |
| `` OutMetadata `` | `` UPCGMetadata* `` | — | — |

`` /Script/PCG.PCGSpatialData:K2_SamplePoint ``

## `` PCGSpatialData:K2_Subtract ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGDifferenceData* ``.

Категория — SpatialData.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOther `` | `` UPCGSpatialData* `` | const | — |

`` /Script/PCG.PCGSpatialData:K2_Subtract ``

## `` PCGSpatialData:K2_UnionWith ``

Возвращает специализированные данные для объединения с другими данными

Результат — `` UPCGUnionData* ``.

Категория — SpatialData.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOther `` | `` UPCGSpatialData* `` | const | — |

`` /Script/PCG.PCGSpatialData:K2_UnionWith ``

## `` PCGSpatialData:ToBasePointDataWithContext ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPCGBasePointData* ``.

Категория — SpatialData.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ContextHandle `` | `` FPCGBlueprintContextHandle `` | out, reference, const | — |

`` /Script/PCG.PCGSpatialData:ToBasePointDataWithContext ``

## `` PCGSpatialData:ToPointData ``

Выполняет дискретизацию данных в точки

Результат — `` UPCGPointData* ``.

Категория — SpatialData.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGSpatialData:ToPointData ``

## `` PCGSpatialData:ToPointDataWithContext ``

Предпочтительно использовать ToBasePointDataWithContext

Результат — `` UPCGPointData* ``.

Категория — SpatialData.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FPCGContext `` | out, reference | — |

`` /Script/PCG.PCGSpatialData:ToPointDataWithContext ``

## `` PCGSpawnActorSettings:GetAllowTemplateActorEditing ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public, Const.

`` /Script/PCG.PCGSpawnActorSettings:GetAllowTemplateActorEditing ``

## `` PCGSplineData:GetMetadataEntryKeysForSplinePoints ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<int64> ``.

Категория — SplineData.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGSplineData:GetMetadataEntryKeysForSplinePoints ``

## `` PCGSplineData:GetSplinePoints ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FSplinePoint> ``.

Категория — SplineData.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGSplineData:GetSplinePoints ``

## `` PCGSplineData:Initialize ``

Инициализация данных сплайна на основе компонента сплайна.

Результат — `` void ``.

Категория — SplineData.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSpline `` | `` USplineComponent* `` | const | — |

`` /Script/PCG.PCGSplineData:Initialize ``

## `` PCGSplineData:K2_Initialize ``

Инициализировать данные сплайна
@param InSplinePoints       Список контрольных точек.
@param bInClosedLoop        Закрыт сплайн, или нет.
@param InTransform          Трансформация сплайна
@param InOptionalEntryKeys  Опциональный список ключей записей метаданных для настройки контрольных точек. Требуется тот же размер, что и для количества контрольных точек.

Результат — `` void ``.

Категория — SplineData.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSplinePoints `` | `` TArray<FSplinePoint> `` | out, reference, const | — |
| `` bInClosedLoop `` | `` bool `` | — | — |
| `` InTransform `` | `` FTransform `` | out, reference, const | — |
| `` InOptionalEntryKeys `` | `` TArray<int64> `` | — | — |

`` /Script/PCG.PCGSplineData:K2_Initialize ``

## `` PCGStaticMeshSpawnerSettings:SetInstancePackerType ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InInstancePackerType `` | `` TSubclassOf<UPCGInstanceDataPackerBase> `` | — | — |

`` /Script/PCG.PCGStaticMeshSpawnerSettings:SetInstancePackerType ``

## `` PCGStaticMeshSpawnerSettings:SetMeshSelectorType ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMeshSelectorType `` | `` TSubclassOf<UPCGMeshSelectorBase> `` | — | — |

`` /Script/PCG.PCGStaticMeshSpawnerSettings:SetMeshSelectorType ``

## `` PCGSubgraphSettings:SubgraphAssetFilter ``

Используется для фильтрации списка подграфов на основе конфигурации графа.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/PCG.PCGSubgraphSettings:SubgraphAssetFilter ``

## `` PCGTexture2DSingleBaseData:GetDensityFunctionEquivalent ``

В метаданных движка назначение этой функции не описано.

Результат — `` EPCGTextureDensityFunction ``.

Флаги — Final, RequiredAPI, Native, Protected, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGTexture2DSingleBaseData:GetDensityFunctionEquivalent ``

## `` PCGTexture2DSingleBaseData:SetDensityFunctionEquivalent ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Protected, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DensityFunction `` | `` EPCGTextureDensityFunction `` | — | — |

`` /Script/PCG.PCGTexture2DSingleBaseData:SetDensityFunctionEquivalent ``

## `` PCGTextureSamplerSettings:GetDensityFunctionEquivalent ``

В метаданных движка назначение этой функции не описано.

Результат — `` EPCGTextureDensityFunction ``.

Флаги — Final, Native, Protected, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGTextureSamplerSettings:GetDensityFunctionEquivalent ``

## `` PCGTextureSamplerSettings:SetDensityFunctionEquivalent ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, Native, Protected, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DensityFunction `` | `` EPCGTextureDensityFunction `` | — | — |

`` /Script/PCG.PCGTextureSamplerSettings:SetDensityFunctionEquivalent ``

## `` PCGUnionData:AddData ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — SpatialData.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InData `` | `` UPCGSpatialData* `` | const | — |

`` /Script/PCG.PCGUnionData:AddData ``

## `` PCGUnionData:Initialize ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — SpatialData.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InA `` | `` UPCGSpatialData* `` | const | — |
| `` InB `` | `` UPCGSpatialData* `` | const | — |

`` /Script/PCG.PCGUnionData:Initialize ``

## `` PCGWorldActor:BP_GetPCGGridSize ``

В метаданных движка назначение этой функции не описано.

Результат — `` int64 ``.

Категория — PCG.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/PCG.PCGWorldActor:BP_GetPCGGridSize ``

