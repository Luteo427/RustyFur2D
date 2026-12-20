# InterchangeTests

[Все модули](README.md)

## `` ActorImportTestFunctions:CheckActorClass ``

Проверить содержание ожидаемого класса в импортированном акторе

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | const | — |
| `` ExpectedClass `` | `` TSubclassOf<AActor> `` | — | — |

`` /Script/InterchangeTests.ActorImportTestFunctions:CheckActorClass ``

## `` ActorImportTestFunctions:CheckActorClassCount ``

Проверить, импортировано или нет предполагаемое количество акторов с заданным классом

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` Class `` | `` TSubclassOf<AActor> `` | — | — |
| `` ExpectedNumberOfActors `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.ActorImportTestFunctions:CheckActorClassCount ``

## `` ActorImportTestFunctions:CheckActorPropertyValue ``

Проверить, содержит ли типовое свойство (с заданным названием) в импортированном акторе предполагаемое значение (или совпадает с ним при помощи Regex)

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | const | — |
| `` PropertyName `` | `` FString `` | — | — |
| `` bUseRegexToMatchValue `` | `` bool `` | — | — |
| `` ExpectedValue `` | `` FString `` | — | — |

`` /Script/InterchangeTests.ActorImportTestFunctions:CheckActorPropertyValue ``

## `` ActorImportTestFunctions:CheckComponentPropertyValue ``

Проверить, содержит ли типовое свойство (с заданным названием) в компоненте импортированного актора (с заданным названием) предполагаемое значение (или совпадает с ним при помощи Regex)

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | const | — |
| `` ComponentName `` | `` FString `` | — | — |
| `` PropertyName `` | `` FString `` | — | — |
| `` bUseRegexToMatchValue `` | `` bool `` | — | — |
| `` ExpectedValue `` | `` FString `` | — | — |

`` /Script/InterchangeTests.ActorImportTestFunctions:CheckComponentPropertyValue ``

## `` ActorImportTestFunctions:CheckImportedActorCount ``

Проверить, импортировано или нет ожидаемое количество акторов

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` ExpectedNumberOfImportedActors `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.ActorImportTestFunctions:CheckImportedActorCount ``

## `` AnimationImportTestFunctions:CheckAnimationFrameNumber ``

Проверить, соответствует ли количество кадров анимации предполагаемому

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimSequence `` | `` UAnimSequence* `` | — | — |
| `` ExpectedFrameNumber `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.AnimationImportTestFunctions:CheckAnimationFrameNumber ``

## `` AnimationImportTestFunctions:CheckAnimationLength ``

Проверить, соответствует ли длительность анимации (в секундах) предполагаемой

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimSequence `` | `` UAnimSequence* `` | — | — |
| `` ExpectedAnimationLength `` | `` float `` | — | — |

`` /Script/InterchangeTests.AnimationImportTestFunctions:CheckAnimationLength ``

## `` AnimationImportTestFunctions:CheckCurveKeyArriveTangent ``

Проверить, содержит ли приходящая касательная заданного опорного кадра кривой для заданного названия кривой предполагаемую приходящую касательную

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimSequence `` | `` UAnimSequence* `` | — | — |
| `` CurveName `` | `` FString `` | — | — |
| `` KeyIndex `` | `` int32 `` | — | — |
| `` ExpectedCurveKeyArriveTangent `` | `` float `` | — | — |

`` /Script/InterchangeTests.AnimationImportTestFunctions:CheckCurveKeyArriveTangent ``

## `` AnimationImportTestFunctions:CheckCurveKeyArriveTangentWeight ``

Проверить, содержит ли вес приходящей касательной заданного опорного кадра кривой для заданного названия кривой вес предполагаемой приходящей касательной

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimSequence `` | `` UAnimSequence* `` | — | — |
| `` CurveName `` | `` FString `` | — | — |
| `` KeyIndex `` | `` int32 `` | — | — |
| `` ExpectedCurveKeyArriveTangentWeight `` | `` float `` | — | — |

`` /Script/InterchangeTests.AnimationImportTestFunctions:CheckCurveKeyArriveTangentWeight ``

## `` AnimationImportTestFunctions:CheckCurveKeyLeaveTangent ``

Проверить, содержит ли исходящая касательная заданного опорного кадра кривой для заданного названия кривой предполагаемую исходящую касательную

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimSequence `` | `` UAnimSequence* `` | — | — |
| `` CurveName `` | `` FString `` | — | — |
| `` KeyIndex `` | `` int32 `` | — | — |
| `` ExpectedCurveKeyLeaveTangent `` | `` float `` | — | — |

`` /Script/InterchangeTests.AnimationImportTestFunctions:CheckCurveKeyLeaveTangent ``

## `` AnimationImportTestFunctions:CheckCurveKeyLeaveTangentWeight ``

Проверить, содержит ли вес исходящей касательной заданного опорного кадра кривой для заданного названия кривой вес предполагаемой исходящей касательной

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimSequence `` | `` UAnimSequence* `` | — | — |
| `` CurveName `` | `` FString `` | — | — |
| `` KeyIndex `` | `` int32 `` | — | — |
| `` ExpectedCurveKeyLeaveTangentWeight `` | `` float `` | — | — |

`` /Script/InterchangeTests.AnimationImportTestFunctions:CheckCurveKeyLeaveTangentWeight ``

## `` AnimationImportTestFunctions:CheckCurveKeyTime ``

Проверить, содержит ли время (в секундах) заданного опорного кадра кривой для заданного названия кривой предполагаемое время (в секундах)

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimSequence `` | `` UAnimSequence* `` | — | — |
| `` CurveName `` | `` FString `` | — | — |
| `` KeyIndex `` | `` int32 `` | — | — |
| `` ExpectedCurveKeyTime `` | `` float `` | — | — |

`` /Script/InterchangeTests.AnimationImportTestFunctions:CheckCurveKeyTime ``

## `` AnimationImportTestFunctions:CheckCurveKeyValue ``

Проверить, содержит ли значение заданного опорного кадра кривой для заданного названия кривой предполагаемое значение

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimSequence `` | `` UAnimSequence* `` | — | — |
| `` CurveName `` | `` FString `` | — | — |
| `` KeyIndex `` | `` int32 `` | — | — |
| `` ExpectedCurveKeyValue `` | `` float `` | — | — |

`` /Script/InterchangeTests.AnimationImportTestFunctions:CheckCurveKeyValue ``

## `` AnimationImportTestFunctions:CheckImportedAnimSequenceCount ``

Проверить, импортировано предполагаемое количество последовательностей анимации или нет

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimSequences `` | `` TArray<UAnimSequence*> `` | out, reference, const | — |
| `` ExpectedNumberOfImportedAnimSequences `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.AnimationImportTestFunctions:CheckImportedAnimSequenceCount ``

## `` AssetImportTestFunctions:CheckImportedMetadataCount ``

Проверить, импортировано или нет ожидаемое количество метаданных для объекта

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | const | — |
| `` ExpectedNumberOfMetadataForThisObject `` | `` int32 `` | const | — |

`` /Script/InterchangeTests.AssetImportTestFunctions:CheckImportedMetadataCount ``

## `` AssetImportTestFunctions:CheckMetadataExist ``

Проверить, существует или нет ключ ожидаемых метаданных объекта.
@Param ExpectedMetadataKey — Ключ метаданных объекта, передаваемый в пакет для извлечения значения метаданных

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | const | — |
| `` ExpectedMetadataKey `` | `` FString `` | — | — |

`` /Script/InterchangeTests.AssetImportTestFunctions:CheckMetadataExist ``

## `` AssetImportTestFunctions:CheckMetadataValue ``

Проверить, импортировано или нет значение ожидаемых метаданных объекта.
@Param ExpectedMetadataKey — Ключ метаданных объекта, передаваемый в пакет для извлечения значения метаданных
@Param ExpectedMetadataValue – Значение для сравнения запроса метаданных объекта с ключом метаданных

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | const | — |
| `` ExpectedMetadataKey `` | `` FString `` | — | — |
| `` ExpectedMetadataValue `` | `` FString `` | — | — |

`` /Script/InterchangeTests.AssetImportTestFunctions:CheckMetadataValue ``

## `` AssetImportTestFunctions:CheckObjectPathHasSubstring ``

Проверка наличия в пути к объекту указанной строки как подстроки.
@Param ExpectedPathString - Строка, которую нужно найти в пути к объекту.

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | const | — |
| `` ExpectedPathString `` | `` FString `` | — | — |

`` /Script/InterchangeTests.AssetImportTestFunctions:CheckObjectPathHasSubstring ``

## `` InterchangeImportTestPlan:RunThisTest ``

Нажмите здесь, чтобы немедленно запустить этот одиночный тест через инфраструктуру автоматизации

Результат — `` void ``.

Категория — Automation.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/InterchangeTests.InterchangeImportTestPlan:RunThisTest ``

## `` InterchangeResultImportTestFunctions:CheckIfErrorOrWarningWasGenerated ``

Проверяет, был ли выдан указанный результат InterchangeResult при импорте

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ResultsContainer `` | `` UInterchangeResultsContainer* `` | — | — |
| `` ErrorOrWarningClass `` | `` TSubclassOf<UInterchangeResult> `` | — | — |
| `` Message `` | `` FString `` | — | — |

`` /Script/InterchangeTests.InterchangeResultImportTestFunctions:CheckIfErrorOrWarningWasGenerated ``

## `` InterchangeTestsBlueprintFunctionLibrary:GetPipelinePropertiesAsJSON ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — Tests.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Pipeline `` | `` UInterchangePipelineBase* `` | — | — |

`` /Script/InterchangeTests.InterchangeTestsBlueprintFunctionLibrary:GetPipelinePropertiesAsJSON ``

## `` LevelSequenceImportTestFunctions:CheckLevelSequenceCount ``

Проверить, импортировано предполагаемое количество видеорядов или нет

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequences `` | `` TArray<ULevelSequence*> `` | out, reference, const | — |
| `` ExpectedNumberOfLevelSequences `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.LevelSequenceImportTestFunctions:CheckLevelSequenceCount ``

## `` LevelSequenceImportTestFunctions:CheckSectionCount ``

Проверить, содержит ли импортированный видеоряд предполагаемое количество секций

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | const | — |
| `` ExpectedNumberOfSections `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.LevelSequenceImportTestFunctions:CheckSectionCount ``

## `` LevelSequenceImportTestFunctions:CheckSectionInterpolationMode ``

Проверить, содержит ли импортированный видеоряд предполагаемый режим интерполяции для заданной секции

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | const | — |
| `` SectionIndex `` | `` int32 `` | — | — |
| `` ExpectedInterpolationMode `` | `` TEnumAsByte<ERichCurveInterpMode> `` | — | — |

`` /Script/InterchangeTests.LevelSequenceImportTestFunctions:CheckSectionInterpolationMode ``

## `` LevelSequenceImportTestFunctions:CheckSequenceLength ``

Проверить, соответствует ли длительность видеоряда (в секундах) предполагаемой

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | const | — |
| `` ExpectedLevelSequenceLength `` | `` float `` | — | — |

`` /Script/InterchangeTests.LevelSequenceImportTestFunctions:CheckSequenceLength ``

## `` LevelVariantSetsImportTestFunctions:CheckBindingsCount ``

Проверить, содержат ли импортированные LevelVariantSets предполагаемое количество привязок для заданного варианта в заданном наборе

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelVariantSets `` | `` ULevelVariantSets* `` | — | — |
| `` VariantSetName `` | `` FString `` | — | — |
| `` VariantName `` | `` FString `` | — | — |
| `` ExpectedNumberOfBindings `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.LevelVariantSetsImportTestFunctions:CheckBindingsCount ``

## `` LevelVariantSetsImportTestFunctions:CheckLevelVariantSetsCount ``

Проверить, импортировано ли предполагаемое количество LevelVariantSets

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelVariantSetsAssets `` | `` TArray<ULevelVariantSets*> `` | out, reference, const | — |
| `` ExpectedNumberOfLevelVariantSets `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.LevelVariantSetsImportTestFunctions:CheckLevelVariantSetsCount ``

## `` LevelVariantSetsImportTestFunctions:CheckVariantSetsCount ``

Проверить, содержат ли импортированные LevelVariantSets предполагаемое количество наборов вариантов

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelVariantSets `` | `` ULevelVariantSets* `` | — | — |
| `` ExpectedNumberOfVariantSets `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.LevelVariantSetsImportTestFunctions:CheckVariantSetsCount ``

## `` LevelVariantSetsImportTestFunctions:CheckVariantsCount ``

Проверить, содержат ли импортированные LevelVariantSets предполагаемое количество вариантов для заданного набора вариантов

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelVariantSets `` | `` ULevelVariantSets* `` | — | — |
| `` VariantSetName `` | `` FString `` | — | — |
| `` ExpectedNumberOfVariants `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.LevelVariantSetsImportTestFunctions:CheckVariantsCount ``

## `` LightImportTestFunctions:CheckLightColor ``

Проверить правильность цвета источника света

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Light `` | `` ALight* `` | — | — |
| `` ExpectedLightColor `` | `` FLinearColor `` | out, reference, const | — |

`` /Script/InterchangeTests.LightImportTestFunctions:CheckLightColor ``

## `` LightImportTestFunctions:CheckLightDirection ``

Проверить правильность направления источника света

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Light `` | `` ALight* `` | — | — |
| `` ExpectedLightDirection `` | `` FVector `` | out, reference, const | — |

`` /Script/InterchangeTests.LightImportTestFunctions:CheckLightDirection ``

## `` LightImportTestFunctions:CheckLightIntensity ``

Проверить правильность яркости света

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Light `` | `` ALight* `` | — | — |
| `` ExpectedLightIntensity `` | `` float `` | — | — |

`` /Script/InterchangeTests.LightImportTestFunctions:CheckLightIntensity ``

## `` LightImportTestFunctions:CheckLightPosition ``

Проверить правильность положения источника света

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Light `` | `` ALight* `` | — | — |
| `` ExpectedLightPosition `` | `` FVector `` | out, reference, const | — |

`` /Script/InterchangeTests.LightImportTestFunctions:CheckLightPosition ``

## `` MaterialImportTestFunctions:CheckBlendMode ``

Проверить, содержит ли импортированный материал предполагаемый режим смешивания

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialInterface `` | `` UMaterialInterface* `` | const | — |
| `` ExpectedBlendMode `` | `` TEnumAsByte<EBlendMode> `` | — | — |

`` /Script/InterchangeTests.MaterialImportTestFunctions:CheckBlendMode ``

## `` MaterialImportTestFunctions:CheckImportedMaterialCount ``

Проверить, импортировано ожидаемое количество материалов или нет

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialInterfaces `` | `` TArray<UMaterialInterface*> `` | out, reference, const | — |
| `` ExpectedNumberOfImportedMaterials `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.MaterialImportTestFunctions:CheckImportedMaterialCount ``

## `` MaterialImportTestFunctions:CheckImportedMaterialInstanceCount ``

Проверить, импортировано ожидаемое количество экземпляров материала или нет

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialInterfaces `` | `` TArray<UMaterialInterface*> `` | out, reference, const | — |
| `` ExpectedNumberOfImportedMaterialInstances `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.MaterialImportTestFunctions:CheckImportedMaterialInstanceCount ``

## `` MaterialImportTestFunctions:CheckIsTwoSided ``

Проверить, содержит ли импортированный материал предполагаемую двустороннюю настройку

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialInterface `` | `` UMaterialInterface* `` | const | — |
| `` ExpectedIsTwoSided `` | `` bool `` | — | — |

`` /Script/InterchangeTests.MaterialImportTestFunctions:CheckIsTwoSided ``

## `` MaterialImportTestFunctions:CheckOpacityMaskClipValue ``

Проверить, содержит ли импортированный материал предполагаемое значение ограничения маски непрозрачности

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialInterface `` | `` UMaterialInterface* `` | const | — |
| `` ExpectedOpacityMaskClipValue `` | `` float `` | — | — |

`` /Script/InterchangeTests.MaterialImportTestFunctions:CheckOpacityMaskClipValue ``

## `` MaterialImportTestFunctions:CheckScalarParameter ``

Проверить, содержит ли импортированный материал предполагаемое значение скалярного параметра

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialInterface `` | `` UMaterialInterface* `` | const | — |
| `` ParameterName `` | `` FString `` | — | — |
| `` ExpectedParameterValue `` | `` float `` | — | — |

`` /Script/InterchangeTests.MaterialImportTestFunctions:CheckScalarParameter ``

## `` MaterialImportTestFunctions:CheckShadingModel ``

Проверить, содержит ли импортированный материал предполагаемую модель теней

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialInterface `` | `` UMaterialInterface* `` | const | — |
| `` ExpectedShadingModel `` | `` TEnumAsByte<EMaterialShadingModel> `` | — | — |

`` /Script/InterchangeTests.MaterialImportTestFunctions:CheckShadingModel ``

## `` MaterialImportTestFunctions:CheckVectorParameter ``

Проверить, содержит ли импортированный материал предполагаемое значение векторного параметра

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialInterface `` | `` UMaterialInterface* `` | const | — |
| `` ParameterName `` | `` FString `` | — | — |
| `` ExpectedParameterValue `` | `` FLinearColor `` | — | — |

`` /Script/InterchangeTests.MaterialImportTestFunctions:CheckVectorParameter ``

## `` MaterialXTestFunctions:CheckConnectedInputCount ``

Проверить, подключено или нет ожидаемое количество входных данных к функции материала MX_StandardSurface

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialInterface `` | `` UMaterialInterface* `` | const | — |
| `` ExpectedNumber `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.MaterialXTestFunctions:CheckConnectedInputCount ``

## `` MaterialXTestFunctions:CheckInputConnected ``

Проверить, подключён или нет конкретный вход функции материала MX_StandardSurface

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialInterface `` | `` UMaterialInterface* `` | const | — |
| `` InputName `` | `` FString `` | — | — |
| `` bIsConnected `` | `` bool `` | — | — |

`` /Script/InterchangeTests.MaterialXTestFunctions:CheckInputConnected ``

## `` PointLightImportTestFunctions:CheckLightFalloffExponent ``

Проверить правильность экспоненты падения освещённости

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Light `` | `` APointLight* `` | — | — |
| `` ExpectedLightFalloff `` | `` float `` | — | — |

`` /Script/InterchangeTests.PointLightImportTestFunctions:CheckLightFalloffExponent ``

## `` SkeletalMeshImportTestFunctions:CheckBoneCount ``

Проверить, содержит или нет сетка предполагаемое количество костей

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` ExpectedNumberOfBones `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckBoneCount ``

## `` SkeletalMeshImportTestFunctions:CheckBonePosition ``

Убедитесь, что кость указанного индекса имеет ожидаемое положение

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` BoneIndex `` | `` int32 `` | — | — |
| `` ExpectedBonePosition `` | `` FVector `` | out, reference, const | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckBonePosition ``

## `` SkeletalMeshImportTestFunctions:CheckImportedSkeletalMeshCount ``

Проверить, импортировано или нет предполагаемое количество скелетных сеток

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Meshes `` | `` TArray<USkeletalMesh*> `` | out, reference, const | — |
| `` ExpectedNumberOfImportedSkeletalMeshes `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckImportedSkeletalMeshCount ``

## `` SkeletalMeshImportTestFunctions:CheckLodCount ``

Проверить, содержит или нет сетка предполагаемое количество уровней детализации

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` ExpectedNumberOfLods `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckLodCount ``

## `` SkeletalMeshImportTestFunctions:CheckMaterialSlotCount ``

Проверить, содержит или нет сетка предполагаемое количество ячеек материалов

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` ExpectedNumberOfMaterialSlots `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckMaterialSlotCount ``

## `` SkeletalMeshImportTestFunctions:CheckMorphTargetCount ``

Проверить, содержит или нет сетка предполагаемое количество целевых объектов морфинга

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` ExpectedNumberOfMorphTargets `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckMorphTargetCount ``

## `` SkeletalMeshImportTestFunctions:CheckMorphTargetName ``

Проверить, соответствует ли длительности импортированное название целевого объекта морфинга

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` MorphTargetIndex `` | `` int32 `` | — | — |
| `` ExpectedMorphTargetName `` | `` FString `` | — | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckMorphTargetName ``

## `` SkeletalMeshImportTestFunctions:CheckRenderTriangleCount ``

Проверить, соответствует ли количество треугольников во встроенных данных отрисовки для данного уровня детализации предполагаемому количеству

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` ExpectedNumberOfRenderTriangles `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckRenderTriangleCount ``

## `` SkeletalMeshImportTestFunctions:CheckRenderVertexCount ``

Проверить, соответствует ли количество вершин во встроенных данных отрисовки для данного уровня детализации предполагаемому количеству

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` ExpectedNumberOfRenderVertices `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckRenderVertexCount ``

## `` SkeletalMeshImportTestFunctions:CheckSectionCount ``

Проверить, содержится ли во встроенных данных отрисовки для данного уровня детализации сетки предполагаемое количество секций

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` ExpectedNumberOfSections `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckSectionCount ``

## `` SkeletalMeshImportTestFunctions:CheckSectionImportedMaterialSlotName ``

Проверить, соответствует ли название ячейки импортированного материала для данной секции в данных отрисовки для данного уровня детализации предполагаемому названию

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |
| `` ExpectedImportedMaterialSlotName `` | `` FString `` | — | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckSectionImportedMaterialSlotName ``

## `` SkeletalMeshImportTestFunctions:CheckSectionMaterialName ``

Проверить, соответствует ли название материала для данной секции в данных отрисовки для данного уровня детализации предполагаемому названию

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |
| `` ExpectedMaterialName `` | `` FString `` | — | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckSectionMaterialName ``

## `` SkeletalMeshImportTestFunctions:CheckSkinnedVertexCountForBone ``

Проверить, что кость с указанным названием содержит оболочку с предполагаемым количеством вершин

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` BoneName `` | `` FString `` | — | — |
| `` bTestFirstAlternateProfile `` | `` bool `` | — | — |
| `` ExpectedSkinnedVertexCount `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckSkinnedVertexCountForBone ``

## `` SkeletalMeshImportTestFunctions:CheckSocketCount ``

Проверить, импортировано ли ожидаемое количество держателей для статичной сетки

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` ExpectedSocketCount `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckSocketCount ``

## `` SkeletalMeshImportTestFunctions:CheckSocketLocation ``

Проверить, содержит ли заданный индекс держателя статичной сетки предполагаемое расположение

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` SocketIndex `` | `` int32 `` | — | — |
| `` ExpectedSocketLocation `` | `` FVector `` | out, reference, const | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckSocketLocation ``

## `` SkeletalMeshImportTestFunctions:CheckSocketName ``

Проверить, содержит ли заданный индекс держателя статичной сетки предполагаемое имя

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` SocketIndex `` | `` int32 `` | — | — |
| `` ExpectedSocketName `` | `` FString `` | — | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckSocketName ``

## `` SkeletalMeshImportTestFunctions:CheckTriangleCountInSection ``

Проверить, содержится ли в этой секции встроенных данных отрисовки для заданного уровня детализации предполагаемое количество треугольников

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |
| `` ExpectedNumberOfTriangles `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckTriangleCountInSection ``

## `` SkeletalMeshImportTestFunctions:CheckUVChannelCount ``

Проверить, содержит ли сетка предполагаемое количество UV-каналов

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` ExpectedNumberOfUVChannels `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckUVChannelCount ``

## `` SkeletalMeshImportTestFunctions:CheckVertexIndexColor ``

Проверить, соответствует или нет вершина с заданным индексом предполагаемой нормали

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` VertexIndex `` | `` int32 `` | — | — |
| `` ExpectedVertexColor `` | `` FColor `` | out, reference, const | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckVertexIndexColor ``

## `` SkeletalMeshImportTestFunctions:CheckVertexIndexNormal ``

Проверить, находится ли вершина заданного индекса в предполагаемой нормали

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` VertexIndex `` | `` int32 `` | — | — |
| `` ExpectedVertexNormal `` | `` FVector `` | out, reference, const | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckVertexIndexNormal ``

## `` SkeletalMeshImportTestFunctions:CheckVertexIndexPosition ``

Проверить, находится ли вершина заданного индекса в предполагаемом месте

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` USkeletalMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` VertexIndex `` | `` int32 `` | — | — |
| `` ExpectedVertexPosition `` | `` FVector `` | out, reference, const | — |

`` /Script/InterchangeTests.SkeletalMeshImportTestFunctions:CheckVertexIndexPosition ``

## `` SkeletonImportTestFunctions:CheckImportedSkeletonCount ``

Проверить, импортировано или нет предполагаемое количество скелетных сеток

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Skeletons `` | `` TArray<USkeleton*> `` | out, reference, const | — |
| `` ExpectedNumberOfImportedSkeletons `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.SkeletonImportTestFunctions:CheckImportedSkeletonCount ``

## `` SpotLightImportTestFunctions:CheckLightInnerConeAngle ``

Проверить правильность угла внутреннего конуса света

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Light `` | `` ASpotLight* `` | — | — |
| `` ExpectedLightInnerConeAngle `` | `` float `` | — | — |

`` /Script/InterchangeTests.SpotLightImportTestFunctions:CheckLightInnerConeAngle ``

## `` SpotLightImportTestFunctions:CheckLightOuterConeAngle ``

Проверить правильность угла внешнего конуса света

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Light `` | `` ASpotLight* `` | — | — |
| `` ExpectedLightOuterConeAngle `` | `` float `` | — | — |

`` /Script/InterchangeTests.SpotLightImportTestFunctions:CheckLightOuterConeAngle ``

## `` StaticMeshImportTestFunctions:CheckAgainstGroundTruth ``

Проверить соответствие статичной сетки эталонному ресурсу

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` MeshToCompare `` | `` TSoftObjectPtr<UStaticMesh> `` | — | — |
| `` bCheckVertexCountEqual `` | `` bool `` | — | `` true `` |
| `` bCheckTriangleCountEqual `` | `` bool `` | — | `` true `` |
| `` bCheckUVChannelCountEqual `` | `` bool `` | — | `` true `` |
| `` bCheckCollisionPrimitiveCountEqual `` | `` bool `` | — | `` true `` |
| `` bCheckVertexPositionsEqual `` | `` bool `` | — | `` true `` |
| `` bCheckNormalsEqual `` | `` bool `` | — | `` true `` |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckAgainstGroundTruth ``

## `` StaticMeshImportTestFunctions:CheckBoundingBoxSize ``

Проверить, совпадает ли размер ограничительной области с заданным значением

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` ExpectedSize `` | `` FVector `` | out, reference, const | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckBoundingBoxSize ``

## `` StaticMeshImportTestFunctions:CheckBoundingBoxSizeGreaterThan ``

Проверить, превышает ли размер ограничительной области заданное значение

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` GreaterThanSize `` | `` FVector `` | out, reference, const | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckBoundingBoxSizeGreaterThan ``

## `` StaticMeshImportTestFunctions:CheckBoundingBoxSizeLessThan ``

Проверить, превышает ли заданное значение размер ограничительной области

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LessThanSize `` | `` FVector `` | out, reference, const | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckBoundingBoxSizeLessThan ``

## `` StaticMeshImportTestFunctions:CheckBuildSettings ``

Проверить, содержит модель источника статичной сетки ожидаемые настройки сборки

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` ExpectedBuildSettings `` | `` FMeshBuildSettings `` | out, reference, const | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckBuildSettings ``

## `` StaticMeshImportTestFunctions:CheckImportedMaterialSlotName ``

Проверить, соответствует ли название ячейки импортированного материала статичной сетки для данного индекса материала предполагаемому названию

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` MaterialIndex `` | `` int32 `` | — | — |
| `` ExpectedImportedMaterialSlotName `` | `` FString `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckImportedMaterialSlotName ``

## `` StaticMeshImportTestFunctions:CheckImportedStaticMeshCount ``

Проверить, импортировано или нет ожидаемое количество статичных сеток

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Meshes `` | `` TArray<UStaticMesh*> `` | out, reference, const | — |
| `` ExpectedNumberOfImportedStaticMeshes `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckImportedStaticMeshCount ``

## `` StaticMeshImportTestFunctions:CheckLodCount ``

Проверить, содержит ли статичная сетка предполагаемое количество уровней детализации

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` ExpectedNumberOfLods `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckLodCount ``

## `` StaticMeshImportTestFunctions:CheckMaterialSlotCount ``

Проверить, содержит ли статичная сетка предполагаемое количество ячеек материалов

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` ExpectedNumberOfMaterialSlots `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckMaterialSlotCount ``

## `` StaticMeshImportTestFunctions:CheckNaniteSettings ``

Проверить, содержит ли статичная сетка ожидаемые настройки системы Nanite

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` ExpectedNaniteSettings `` | `` FMeshNaniteSettings `` | out, reference, const | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckNaniteSettings ``

## `` StaticMeshImportTestFunctions:CheckPolygonCount ``

Проверить, содержит ли описание сетки предполагаемое количество полигонов для заданного уровня детализации

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` ExpectedNumberOfPolygons `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckPolygonCount ``

## `` StaticMeshImportTestFunctions:CheckPolygonCountInPolygonGroup ``

Проверить, содержится ли в заданной группе полигонов с описанием сетки для данного уровня детализации предполагаемое количество полигонов

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` PolygonGroupIndex `` | `` int32 `` | — | — |
| `` ExpectedNumberOfPolygons `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckPolygonCountInPolygonGroup ``

## `` StaticMeshImportTestFunctions:CheckPolygonGroupCount ``

Проверить, содержит ли описание сетки предполагаемое количество групп полигонов для заданного уровня детализации

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` ExpectedNumberOfPolygonGroups `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckPolygonGroupCount ``

## `` StaticMeshImportTestFunctions:CheckPolygonGroupImportedMaterialSlotName ``

Проверить, соответствует ли название ячейки материала с описанием сетки для заданной группы полигонов в данном уровне детализации предполагаемому названию

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` PolygonGroupIndex `` | `` int32 `` | — | — |
| `` ExpectedImportedMaterialSlotName `` | `` FString `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckPolygonGroupImportedMaterialSlotName ``

## `` StaticMeshImportTestFunctions:CheckRenderHasVertexColors ``

Проверить, содержат ли данные отрисовки какие-либо цвета вершин данного уровня детализации

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` bExpectedHasVertexColors `` | `` bool `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckRenderHasVertexColors ``

## `` StaticMeshImportTestFunctions:CheckRenderTriangleCount ``

Проверить, содержат ли данные отрисовки предполагаемое количество треугольников для заданного уровня детализации

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` ExpectedTotalNumberOfTriangles `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckRenderTriangleCount ``

## `` StaticMeshImportTestFunctions:CheckRenderUVChannelCount ``

Проверить, содержат ли данные отрисовки предполагаемое количество UV-каналов

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` ExpectedNumberOfUVChannels `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckRenderUVChannelCount ``

## `` StaticMeshImportTestFunctions:CheckRenderVertexCount ``

Проверить, соответствует ли количество вершин с данными отрисовки для заданного уровня детализации предполагаемому количеству

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` ExpectedNumberOfRenderVertices `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckRenderVertexCount ``

## `` StaticMeshImportTestFunctions:CheckRenderVertexIndexColor ``

Проверить, содержит ли индекс вершины с данными отрисовки для данного уровня детализации предполагаемый цвет вершины

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` VertexIndex `` | `` int32 `` | — | — |
| `` ExpectedVertexColor `` | `` FColor `` | out, reference, const | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckRenderVertexIndexColor ``

## `` StaticMeshImportTestFunctions:CheckRenderVertexIndexNormal ``

Проверить, содержит ли индекс вершин с данными отрисовки для данного уровня детализации предполагаемую нормаль вершины

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` VertexIndex `` | `` int32 `` | — | — |
| `` ExpectedVertexNormal `` | `` FVector4f `` | out, reference, const | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckRenderVertexIndexNormal ``

## `` StaticMeshImportTestFunctions:CheckSectionCount ``

Проверить, содержат ли данные отрисовки для данного уровня детализации сетки предполагаемое количество секций

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` ExpectedNumberOfSections `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckSectionCount ``

## `` StaticMeshImportTestFunctions:CheckSectionImportedMaterialSlotName ``

Проверить, указывает ли индекс секции во встроенных данных отрисовки для заданного уровня детализации на предполагаемое название ячейки импортированного материала

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |
| `` ExpectedImportedMaterialSlotName `` | `` FString `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckSectionImportedMaterialSlotName ``

## `` StaticMeshImportTestFunctions:CheckSectionMaterialIndex ``

Проверить, указывает ли индекс секции во встроенных данных отрисовки для заданного уровня детализации на предполагаемый индекс материала

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |
| `` ExpectedMaterialIndex `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckSectionMaterialIndex ``

## `` StaticMeshImportTestFunctions:CheckSectionMaterialName ``

Проверить, указывает ли индекс секции во встроенных данных отрисовки для заданного уровня детализации на предполагаемый материал

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` SectionIndex `` | `` int32 `` | — | — |
| `` ExpectedMaterialName `` | `` FString `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckSectionMaterialName ``

## `` StaticMeshImportTestFunctions:CheckSimpleCollisionPrimitiveCount ``

Проверить, импортировано ли предполагаемое количество примитивов для простых коллизий в статичной сетке

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` ExpectedSphereElementCount `` | `` int32 `` | — | — |
| `` ExpectedBoxElementCount `` | `` int32 `` | — | — |
| `` ExpectedCapsuleElementCount `` | `` int32 `` | — | — |
| `` ExpectedConvexElementCount `` | `` int32 `` | — | — |
| `` ExpectedTaperedCapsuleElementCount `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckSimpleCollisionPrimitiveCount ``

## `` StaticMeshImportTestFunctions:CheckSocketCount ``

Проверить, импортировано ли ожидаемое количество держателей для статичной сетки

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` ExpectedSocketCount `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckSocketCount ``

## `` StaticMeshImportTestFunctions:CheckSocketLocation ``

Проверить, содержит ли заданный индекс держателя статичной сетки предполагаемое расположение

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` SocketIndex `` | `` int32 `` | — | — |
| `` ExpectedSocketLocation `` | `` FVector `` | out, reference, const | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckSocketLocation ``

## `` StaticMeshImportTestFunctions:CheckSocketName ``

Проверить, содержит ли заданный индекс держателя статичной сетки предполагаемое имя

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` SocketIndex `` | `` int32 `` | — | — |
| `` ExpectedSocketName `` | `` FString `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckSocketName ``

## `` StaticMeshImportTestFunctions:CheckThatMeshHasQuadsOrNgons ``

Проверить, содержит ли описание сетки четырёхугольники или n-угольники

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` bMeshHasQuadsOrNgons `` | `` bool `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckThatMeshHasQuadsOrNgons ``

## `` StaticMeshImportTestFunctions:CheckTriangleCount ``

Проверить, содержит ли описание сетки предполагаемое количество треугольников для заданного уровня детализации

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` ExpectedTotalNumberOfTriangles `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckTriangleCount ``

## `` StaticMeshImportTestFunctions:CheckTriangleCountInPolygonGroup ``

Проверить, содержится ли в заданной группе полигонов с описанием сетки для данного уровня детализации предполагаемое количество треугольников

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` PolygonGroupIndex `` | `` int32 `` | — | — |
| `` ExpectedNumberOfTriangles `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckTriangleCountInPolygonGroup ``

## `` StaticMeshImportTestFunctions:CheckUVChannelCount ``

Проверить, содержит ли описание сетки предполагаемое количество UV-каналов

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` ExpectedNumberOfUVChannels `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckUVChannelCount ``

## `` StaticMeshImportTestFunctions:CheckVertexCount ``

Проверить, соответствует ли количество вершин из описания сетки для заданного уровня детализации предполагаемому количеству

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` ExpectedNumberOfVertices `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckVertexCount ``

## `` StaticMeshImportTestFunctions:CheckVertexIndexPosition ``

Проверить, находится ли вершина заданного индекса из описания сетки в предполагаемом месте

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mesh `` | `` UStaticMesh* `` | — | — |
| `` LodIndex `` | `` int32 `` | — | — |
| `` VertexIndex `` | `` int32 `` | — | — |
| `` ExpectedVertexPosition `` | `` FVector `` | out, reference, const | — |

`` /Script/InterchangeTests.StaticMeshImportTestFunctions:CheckVertexIndexPosition ``

## `` TextureImportTestFunctions:CheckImportedTextureCount ``

Проверить, импортировано ожидаемое количество текстур или нет

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Textures `` | `` TArray<UTexture*> `` | out, reference, const | — |
| `` ExpectedNumberOfImportedTextures `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.TextureImportTestFunctions:CheckImportedTextureCount ``

## `` TextureImportTestFunctions:CheckTextureAddressX ``

Проверить, содержит ли импортированная текстура предполагаемый режим адресации для оси X

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Texture `` | `` UTexture* `` | const | — |
| `` ExpectedTextureAddressX `` | `` TEnumAsByte<TextureAddress> `` | — | — |

`` /Script/InterchangeTests.TextureImportTestFunctions:CheckTextureAddressX ``

## `` TextureImportTestFunctions:CheckTextureAddressY ``

Проверить, содержит ли импортированная текстура предполагаемый режим адресации для оси Y

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Texture `` | `` UTexture* `` | const | — |
| `` ExpectedTextureAddressY `` | `` TEnumAsByte<TextureAddress> `` | — | — |

`` /Script/InterchangeTests.TextureImportTestFunctions:CheckTextureAddressY ``

## `` TextureImportTestFunctions:CheckTextureAddressZ ``

Проверить, содержит ли импортированная текстура предполагаемый режим адресации для оси Z

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Texture `` | `` UTexture* `` | const | — |
| `` ExpectedTextureAddressZ `` | `` TEnumAsByte<TextureAddress> `` | — | — |

`` /Script/InterchangeTests.TextureImportTestFunctions:CheckTextureAddressZ ``

## `` TextureImportTestFunctions:CheckTextureFilter ``

Проверить, содержит ли импортированная текстура предполагаемый режим фильтрации

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Texture `` | `` UTexture* `` | const | — |
| `` ExpectedTextureFilter `` | `` TEnumAsByte<TextureFilter> `` | — | — |

`` /Script/InterchangeTests.TextureImportTestFunctions:CheckTextureFilter ``

## `` TextureImportTestFunctions:CheckTextureType ``

Проверить, относится ли импортированная текстура к конкретному типу

Результат — `` FInterchangeTestFunctionResult ``.

Флаги — Final, RequiredAPI, Exec, Native, Static, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Textures `` | `` TArray<UTexture*> `` | out, reference, const | — |
| `` ExpectedTextureType `` | `` TSubclassOf<UTexture> `` | — | — |
| `` ExpectedNumber `` | `` int32 `` | — | — |

`` /Script/InterchangeTests.TextureImportTestFunctions:CheckTextureType ``

