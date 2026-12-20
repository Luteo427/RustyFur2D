# VariantManagerContent

[Все модули](README.md)

## `` LevelVariantSets:GetNumVariantSets ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — LevelVariantSets.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/VariantManagerContent.LevelVariantSets:GetNumVariantSets ``

## `` LevelVariantSets:GetVariantSet ``

В метаданных движка назначение этой функции не описано.

Результат — `` UVariantSet* ``.

Категория — LevelVariantSets.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VariantSetIndex `` | `` int32 `` | — | — |

`` /Script/VariantManagerContent.LevelVariantSets:GetVariantSet ``

## `` LevelVariantSets:GetVariantSetByName ``

В метаданных движка назначение этой функции не описано.

Результат — `` UVariantSet* ``.

Категория — LevelVariantSets.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VariantSetName `` | `` FString `` | — | — |

`` /Script/VariantManagerContent.LevelVariantSets:GetVariantSetByName ``

## `` LevelVariantSets:GetVariantSetIndex ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — LevelVariantSets.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VariantSetName `` | `` FString `` | — | — |

`` /Script/VariantManagerContent.LevelVariantSets:GetVariantSetIndex ``

## `` LevelVariantSetsActor:GetLevelVariantSets ``

Возвращает ресурс LevelVariantSets, опционально загружает его (при необходимости)

Результат — `` ULevelVariantSets* ``.

Категория — LevelVariantSets.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bLoad `` | `` bool `` | — | `` false `` |

`` /Script/VariantManagerContent.LevelVariantSetsActor:GetLevelVariantSets ``

## `` LevelVariantSetsActor:SetLevelVariantSets ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — LevelVariantSets.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVariantSets `` | `` ULevelVariantSets* `` | — | — |

`` /Script/VariantManagerContent.LevelVariantSetsActor:SetLevelVariantSets ``

## `` LevelVariantSetsActor:SwitchOnVariantByIndex ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — LevelVariantSets.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VariantSetIndex `` | `` int32 `` | — | — |
| `` VariantIndex `` | `` int32 `` | — | — |

`` /Script/VariantManagerContent.LevelVariantSetsActor:SwitchOnVariantByIndex ``

## `` LevelVariantSetsActor:SwitchOnVariantByName ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — LevelVariantSets.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VariantSetName `` | `` FString `` | — | — |
| `` VariantName `` | `` FString `` | — | — |

`` /Script/VariantManagerContent.LevelVariantSetsActor:SwitchOnVariantByName ``

## `` PropertyValue:GetFullDisplayString ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — PropertyValue.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VariantManagerContent.PropertyValue:GetFullDisplayString ``

## `` PropertyValue:GetPropertyTooltip ``

В метаданных движка назначение этой функции не описано.

Результат — `` FText ``.

Категория — PropertyValue.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VariantManagerContent.PropertyValue:GetPropertyTooltip ``

## `` PropertyValue:HasRecordedData ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — PropertyValue.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VariantManagerContent.PropertyValue:HasRecordedData ``

## `` SwitchActor:GetOptions ``

Возвращает дочерние акторы, которые являются доступными вариантами, в фиксированном порядке, который может отличаться от отображаемого в окне сборки уровня

Результат — `` TArray<AActor*> ``.

Категория — SwitchActor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VariantManagerContent.SwitchActor:GetOptions ``

## `` SwitchActor:GetSelectedOption ``

Если видимым в нашем случае является только один дочерний актор, возвращается указатель на него. В ином случае происходит возврат значения nullptr

Результат — `` int32 ``.

Категория — SwitchActor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VariantManagerContent.SwitchActor:GetSelectedOption ``

## `` SwitchActor:SelectOption ``

Выбрать один из доступных вариантов по индексу

Результат — `` void ``.

Категория — SwitchActor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OptionIndex `` | `` int32 `` | — | — |

`` /Script/VariantManagerContent.SwitchActor:SelectOption ``

## `` Variant:AddDependency ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Variant|Dependencies.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Dependency `` | `` FVariantDependency `` | out | — |

`` /Script/VariantManagerContent.Variant:AddDependency ``

## `` Variant:DeleteDependency ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Variant|Dependencies.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | — | — |

`` /Script/VariantManagerContent.Variant:DeleteDependency ``

## `` Variant:GetActor ``

В метаданных движка назначение этой функции не описано.

Результат — `` AActor* ``.

Категория — Variant.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorIndex `` | `` int32 `` | — | — |

`` /Script/VariantManagerContent.Variant:GetActor ``

## `` Variant:GetDependency ``

Получить зависимость в индексе \'Index\' по значению. Произойдёт сбой, если индекс будет недопустимым

Результат — `` FVariantDependency ``.

Категория — Variant|Dependencies.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | — | — |

`` /Script/VariantManagerContent.Variant:GetDependency ``

## `` Variant:GetDependents ``

Возвращает все варианты, от которых зависит этот вариант

Результат — `` TArray<UVariant*> ``.

Категория — Variant|Dependencies.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelVariantSets `` | `` ULevelVariantSets* `` | — | — |
| `` bOnlyEnabledDependencies `` | `` bool `` | — | — |

`` /Script/VariantManagerContent.Variant:GetDependents ``

## `` Variant:GetDisplayText ``

В метаданных движка назначение этой функции не описано.

Результат — `` FText ``.

Категория — Variant.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VariantManagerContent.Variant:GetDisplayText ``

## `` Variant:GetNumActors ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Variant.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/VariantManagerContent.Variant:GetNumActors ``

## `` Variant:GetNumDependencies ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Variant|Dependencies.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/VariantManagerContent.Variant:GetNumDependencies ``

## `` Variant:GetParent ``

В метаданных движка назначение этой функции не описано.

Результат — `` UVariantSet* ``.

Категория — Variant.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/VariantManagerContent.Variant:GetParent ``

## `` Variant:GetThumbnail ``

Получает миниатюру, используемую в настоящее время для этого варианта

Результат — `` UTexture2D* ``.

Категория — Variant|Thumbnail.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/VariantManagerContent.Variant:GetThumbnail ``

## `` Variant:IsActive ``

Возвращает значение true, если ни одно из наших свойств не сохранено

Результат — `` bool ``.

Категория — Variant.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/VariantManagerContent.Variant:IsActive ``

## `` Variant:SetDependency ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Variant|Dependencies.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | — | — |
| `` Dependency `` | `` FVariantDependency `` | out | — |

`` /Script/VariantManagerContent.Variant:SetDependency ``

## `` Variant:SetDisplayText ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Variant.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewDisplayText `` | `` FText `` | out, reference, const | — |

`` /Script/VariantManagerContent.Variant:SetDisplayText ``

## `` Variant:SetThumbnailFromCamera ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Variant|Thumbnail.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` CameraTransform `` | `` FTransform `` | out, reference, const | — |
| `` FOVDegrees `` | `` float `` | — | `` 50.000000 `` |
| `` MinZ `` | `` float `` | — | `` 50.000000 `` |
| `` Gamma `` | `` float `` | — | `` 2.200000 `` |

`` /Script/VariantManagerContent.Variant:SetThumbnailFromCamera ``

## `` Variant:SetThumbnailFromEditorViewport ``

Задаёт миниатюру из активного окна просмотра редактора. Не выполняет никаких действий, если редактор недоступен

Результат — `` void ``.

Категория — Variant|Thumbnail.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/VariantManagerContent.Variant:SetThumbnailFromEditorViewport ``

## `` Variant:SetThumbnailFromFile ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Variant|Thumbnail.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FilePath `` | `` FString `` | — | — |

`` /Script/VariantManagerContent.Variant:SetThumbnailFromFile ``

## `` Variant:SetThumbnailFromObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Variant|Thumbnail.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectThumbnail `` | `` UObject* `` | — | — |

`` /Script/VariantManagerContent.Variant:SetThumbnailFromObject ``

## `` Variant:SetThumbnailFromTexture ``

Устанавливает миниатюру для использования с этим вариантом. Для очистки может получить значение nullptr

Результат — `` void ``.

Категория — Variant|Thumbnail.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewThumbnail `` | `` UTexture2D* `` | — | — |

`` /Script/VariantManagerContent.Variant:SetThumbnailFromTexture ``

## `` Variant:SwitchOn ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Variant.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/VariantManagerContent.Variant:SwitchOn ``

## `` VariantSet:GetDisplayText ``

В метаданных движка назначение этой функции не описано.

Результат — `` FText ``.

Категория — VariantSet.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VariantManagerContent.VariantSet:GetDisplayText ``

## `` VariantSet:GetNumVariants ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — VariantSet.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/VariantManagerContent.VariantSet:GetNumVariants ``

## `` VariantSet:GetParent ``

В метаданных движка назначение этой функции не описано.

Результат — `` ULevelVariantSets* ``.

Категория — VariantSet.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/VariantManagerContent.VariantSet:GetParent ``

## `` VariantSet:GetThumbnail ``

Получает миниатюру, используемую в настоящее время для этого набора вариантов

Результат — `` UTexture2D* ``.

Категория — VariantSet|Thumbnail.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/VariantManagerContent.VariantSet:GetThumbnail ``

## `` VariantSet:GetVariant ``

В метаданных движка назначение этой функции не описано.

Результат — `` UVariant* ``.

Категория — VariantSet.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VariantIndex `` | `` int32 `` | — | — |

`` /Script/VariantManagerContent.VariantSet:GetVariant ``

## `` VariantSet:GetVariantByName ``

В метаданных движка назначение этой функции не описано.

Результат — `` UVariant* ``.

Категория — VariantSet.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VariantName `` | `` FString `` | — | — |

`` /Script/VariantManagerContent.VariantSet:GetVariantByName ``

## `` VariantSet:GetVariantIndex ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — VariantSet.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Var `` | `` UVariant* `` | — | — |

`` /Script/VariantManagerContent.VariantSet:GetVariantIndex ``

## `` VariantSet:GetVariantIndexByName ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — VariantSet.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VariantName `` | `` FString `` | — | — |

`` /Script/VariantManagerContent.VariantSet:GetVariantIndexByName ``

## `` VariantSet:SetDisplayText ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantSet.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewDisplayText `` | `` FText `` | out, reference, const | — |

`` /Script/VariantManagerContent.VariantSet:SetDisplayText ``

## `` VariantSet:SetThumbnailFromCamera ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantSet|Thumbnail.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` CameraTransform `` | `` FTransform `` | out, reference, const | — |
| `` FOVDegrees `` | `` float `` | — | `` 50.000000 `` |
| `` MinZ `` | `` float `` | — | `` 50.000000 `` |
| `` Gamma `` | `` float `` | — | `` 2.200000 `` |

`` /Script/VariantManagerContent.VariantSet:SetThumbnailFromCamera ``

## `` VariantSet:SetThumbnailFromEditorViewport ``

Задаёт миниатюру из активного окна просмотра редактора. Не выполняет никаких действий, если редактор недоступен

Результат — `` void ``.

Категория — VariantSet|Thumbnail.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/VariantManagerContent.VariantSet:SetThumbnailFromEditorViewport ``

## `` VariantSet:SetThumbnailFromFile ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantSet|Thumbnail.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FilePath `` | `` FString `` | — | — |

`` /Script/VariantManagerContent.VariantSet:SetThumbnailFromFile ``

## `` VariantSet:SetThumbnailFromObject ``

Устанавливает миниатюру для использования с этим набором вариантов. Для очистки может получить значение nullptr

Результат — `` void ``.

Категория — VariantSet|Thumbnail.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectThumbnail `` | `` UObject* `` | — | — |

`` /Script/VariantManagerContent.VariantSet:SetThumbnailFromObject ``

## `` VariantSet:SetThumbnailFromTexture ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantSet|Thumbnail.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewThumbnail `` | `` UTexture2D* `` | — | — |

`` /Script/VariantManagerContent.VariantSet:SetThumbnailFromTexture ``

