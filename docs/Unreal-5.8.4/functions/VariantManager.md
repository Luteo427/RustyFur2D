# VariantManager

[Все модули](README.md)

## `` VariantManagerBlueprintLibrary:AddActorBinding ``

Привязывает актора к варианту, создавая внутри VariantObjectBinding

Результат — `` void ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Variant `` | `` UVariant* `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:AddActorBinding ``

## `` VariantManagerBlueprintLibrary:AddDependency ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Variant `` | `` UVariant* `` | — | — |
| `` Dependency `` | `` FVariantDependency `` | out, reference | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:AddDependency ``

## `` VariantManagerBlueprintLibrary:AddFunctionCaller ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — VariantManager|FunctionCallers.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Variant `` | `` UVariant* `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |
| `` FunctionName `` | `` FName `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:AddFunctionCaller ``

## `` VariantManagerBlueprintLibrary:AddVariant ``

Добавляет вариант в список вариантов VariantSet

Результат — `` void ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VariantSet `` | `` UVariantSet* `` | — | — |
| `` Variant `` | `` UVariant* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:AddVariant ``

## `` VariantManagerBlueprintLibrary:AddVariantSet ``

Добавляет VariantSet в список наборов вариантов LevelVariantSets

Результат — `` void ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelVariantSets `` | `` ULevelVariantSets* `` | — | — |
| `` VariantSet `` | `` UVariantSet* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:AddVariantSet ``

## `` VariantManagerBlueprintLibrary:Apply ``

Применяет записанные данные из PropVal к актору, с которого они были захвачены

Результат — `` void ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PropVal `` | `` UPropertyValue* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:Apply ``

## `` VariantManagerBlueprintLibrary:CaptureProperty ``

Ищет привязку актора к Actor внутри Variant и пытается захватить свойство с PropertyPath
В случае успеха возвращает захваченное значение UPropertyValue, в противном случае — nullptr.

Результат — `` UPropertyValue* ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Variant `` | `` UVariant* `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |
| `` PropertyPath `` | `` FString `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:CaptureProperty ``

## `` VariantManagerBlueprintLibrary:CreateFunctionCaller ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — VariantManager|FunctionCallers.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Variant `` | `` UVariant* `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |
| `` FunctionName `` | `` FName `` | — | — |
| `` Signature `` | `` EVariantFunctionCallerSignature `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:CreateFunctionCaller ``

## `` VariantManagerBlueprintLibrary:CreateLevelVariantSetsActor ``

Создаёт новый ALevelVariantSetsActor в текущей сцене и назначает ему LevelVariantSetsAsset

Результат — `` ALevelVariantSetsActor* ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelVariantSetsAsset `` | `` ULevelVariantSets* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:CreateLevelVariantSetsActor ``

## `` VariantManagerBlueprintLibrary:CreateLevelVariantSetsAsset ``

Создаёт новый ресурс LevelVariantSetsAsset с названием AssetName (например, \'MyLevelVariantSets\') в пути к контенту AssetPath (например, \'/Game\')

Результат — `` ULevelVariantSets* ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetName `` | `` FString `` | — | — |
| `` AssetPath `` | `` FString `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:CreateLevelVariantSetsAsset ``

## `` VariantManagerBlueprintLibrary:DeleteDependency ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Variant `` | `` UVariant* `` | — | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:DeleteDependency ``

## `` VariantManagerBlueprintLibrary:GetCapturableProperties ``

Возвращает путь к свойству для всех свойств, которые можно захватить для актора. Также будет
вместо этого обрабатывать получение класса актора.

Результат — `` TArray<FString> ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorOrClass `` | `` UObject* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetCapturableProperties ``

## `` VariantManagerBlueprintLibrary:GetCapturedProperties ``

Возвращает свойства, которые были захвачены для этого актора в Variant

Результат — `` TArray<UPropertyValue*> ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Variant `` | `` UVariant* `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetCapturedProperties ``

## `` VariantManagerBlueprintLibrary:GetDependencies ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FVariantDependency> ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Variant `` | `` UVariant* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetDependencies ``

## `` VariantManagerBlueprintLibrary:GetFunctionCallerArguments ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — VariantManager|FunctionCallers.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Variant `` | `` UVariant* `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |
| `` FunctionName `` | `` FName `` | — | — |
| `` Arguments `` | `` TMap<FName,FString> `` | out | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetFunctionCallerArguments ``

## `` VariantManagerBlueprintLibrary:GetFunctionCallerNames ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Категория — VariantManager|FunctionCallers.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Variant `` | `` UVariant* `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetFunctionCallerNames ``

## `` VariantManagerBlueprintLibrary:GetOrCreateDirectorBlueprint ``

В метаданных движка назначение этой функции не описано.

Результат — `` UBlueprint* ``.

Категория — VariantManager|FunctionCallers.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Variant `` | `` UVariant* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetOrCreateDirectorBlueprint ``

## `` VariantManagerBlueprintLibrary:GetPropertyTypeString ``

Это позволяет языку сценариев определить тип свойства C++, с которым он работает

Результат — `` FString ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PropVal `` | `` UPropertyValue* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetPropertyTypeString ``

## `` VariantManagerBlueprintLibrary:GetValueBool ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetValueBool ``

## `` VariantManagerBlueprintLibrary:GetValueColor ``

В метаданных движка назначение этой функции не описано.

Результат — `` FColor ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetValueColor ``

## `` VariantManagerBlueprintLibrary:GetValueFloat ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetValueFloat ``

## `` VariantManagerBlueprintLibrary:GetValueInt ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetValueInt ``

## `` VariantManagerBlueprintLibrary:GetValueIntPoint ``

В метаданных движка назначение этой функции не описано.

Результат — `` FIntPoint ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetValueIntPoint ``

## `` VariantManagerBlueprintLibrary:GetValueLinearColor ``

В метаданных движка назначение этой функции не описано.

Результат — `` FLinearColor ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetValueLinearColor ``

## `` VariantManagerBlueprintLibrary:GetValueObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` UObject* ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetValueObject ``

## `` VariantManagerBlueprintLibrary:GetValueQuat ``

В метаданных движка назначение этой функции не описано.

Результат — `` FQuat ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetValueQuat ``

## `` VariantManagerBlueprintLibrary:GetValueRotator ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRotator ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetValueRotator ``

## `` VariantManagerBlueprintLibrary:GetValueString ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetValueString ``

## `` VariantManagerBlueprintLibrary:GetValueVector ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetValueVector ``

## `` VariantManagerBlueprintLibrary:GetValueVector2D ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector2D ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetValueVector2D ``

## `` VariantManagerBlueprintLibrary:GetValueVector4 ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector4 ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:GetValueVector4 ``

## `` VariantManagerBlueprintLibrary:Record ``

Записывает новые данные для PropVal, захваченные с актора

Результат — `` void ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PropVal `` | `` UPropertyValue* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:Record ``

## `` VariantManagerBlueprintLibrary:RemoveActorBinding ``

Удаляет привязку актора к актору из варианта, если она есть

Результат — `` void ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Variant `` | `` UVariant* `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:RemoveActorBinding ``

## `` VariantManagerBlueprintLibrary:RemoveActorBindingByName ``

Осуществляет поиск актора с привязкой к актору с ActorLabel в пределах варианта и удаляет его, если таковой существует

Результат — `` void ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Variant `` | `` UVariant* `` | — | — |
| `` ActorName `` | `` FString `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:RemoveActorBindingByName ``

## `` VariantManagerBlueprintLibrary:RemoveCapturedProperty ``

Удаляет запись свойства из привязки актора в пределах варианта, если таковой существует

Результат — `` void ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Variant `` | `` UVariant* `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |
| `` Property `` | `` UPropertyValue* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:RemoveCapturedProperty ``

## `` VariantManagerBlueprintLibrary:RemoveCapturedPropertyByName ``

Удаляет запись свойства с PropertyPath из привязки актора в пределах варианта, если таковой существует

Результат — `` void ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Variant `` | `` UVariant* `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |
| `` PropertyPath `` | `` FString `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:RemoveCapturedPropertyByName ``

## `` VariantManagerBlueprintLibrary:RemoveFunctionCaller ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — VariantManager|FunctionCallers.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Variant `` | `` UVariant* `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |
| `` FunctionName `` | `` FName `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:RemoveFunctionCaller ``

## `` VariantManagerBlueprintLibrary:RemoveVariant ``

Удаляет вариант из списка VariantSet, если он является родительским

Результат — `` void ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VariantSet `` | `` UVariantSet* `` | — | — |
| `` Variant `` | `` UVariant* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:RemoveVariant ``

## `` VariantManagerBlueprintLibrary:RemoveVariantByName ``

Осуществляет поиск варианта с VariantName в пределах VariantSet и удаляет его, если таковой существует

Результат — `` void ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VariantSet `` | `` UVariantSet* `` | — | — |
| `` VariantName `` | `` FString `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:RemoveVariantByName ``

## `` VariantManagerBlueprintLibrary:RemoveVariantSet ``

Удаляет VariantSet из списка LevelVariantSets, если он является родительским

Результат — `` void ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelVariantSets `` | `` ULevelVariantSets* `` | — | — |
| `` VariantSet `` | `` UVariantSet* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:RemoveVariantSet ``

## `` VariantManagerBlueprintLibrary:RemoveVariantSetByName ``

Осуществляет поиск набора вариантов с VariantSetName в пределах LevelVariantSets и удаляет его, если таковой существует

Результат — `` void ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelVariantSets `` | `` ULevelVariantSets* `` | — | — |
| `` VariantSetName `` | `` FString `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:RemoveVariantSetByName ``

## `` VariantManagerBlueprintLibrary:SetDependency ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantManager.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Variant `` | `` UVariant* `` | — | — |
| `` Index `` | `` int32 `` | — | — |
| `` Dependency `` | `` FVariantDependency `` | out, reference | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:SetDependency ``

## `` VariantManagerBlueprintLibrary:SetValueBool ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |
| `` InValue `` | `` bool `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:SetValueBool ``

## `` VariantManagerBlueprintLibrary:SetValueColor ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |
| `` InValue `` | `` FColor `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:SetValueColor ``

## `` VariantManagerBlueprintLibrary:SetValueFloat ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |
| `` InValue `` | `` float `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:SetValueFloat ``

## `` VariantManagerBlueprintLibrary:SetValueInt ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |
| `` InValue `` | `` int32 `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:SetValueInt ``

## `` VariantManagerBlueprintLibrary:SetValueIntPoint ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |
| `` InValue `` | `` FIntPoint `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:SetValueIntPoint ``

## `` VariantManagerBlueprintLibrary:SetValueLinearColor ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |
| `` InValue `` | `` FLinearColor `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:SetValueLinearColor ``

## `` VariantManagerBlueprintLibrary:SetValueObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |
| `` InValue `` | `` UObject* `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:SetValueObject ``

## `` VariantManagerBlueprintLibrary:SetValueQuat ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |
| `` InValue `` | `` FQuat `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:SetValueQuat ``

## `` VariantManagerBlueprintLibrary:SetValueRotator ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |
| `` InValue `` | `` FRotator `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:SetValueRotator ``

## `` VariantManagerBlueprintLibrary:SetValueString ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |
| `` InValue `` | `` FString `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:SetValueString ``

## `` VariantManagerBlueprintLibrary:SetValueVector ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |
| `` InValue `` | `` FVector `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:SetValueVector ``

## `` VariantManagerBlueprintLibrary:SetValueVector2D ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |
| `` InValue `` | `` FVector2D `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:SetValueVector2D ``

## `` VariantManagerBlueprintLibrary:SetValueVector4 ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — VariantManager|PropertyAccessors.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Property `` | `` UPropertyValue* `` | — | — |
| `` InValue `` | `` FVector4 `` | — | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:SetValueVector4 ``

## `` VariantManagerBlueprintLibrary:UpdateFunctionCallerArguments ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — VariantManager|FunctionCallers.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Variant `` | `` UVariant* `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |
| `` FunctionName `` | `` FName `` | — | — |
| `` Arguments `` | `` TMap<FName,FString> `` | out, reference, const | — |

`` /Script/VariantManager.VariantManagerBlueprintLibrary:UpdateFunctionCallerArguments ``

