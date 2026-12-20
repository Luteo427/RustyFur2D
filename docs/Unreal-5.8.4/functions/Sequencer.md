# Sequencer

[Все модули](README.md)

## `` SequencerModuleOutlinerScriptingObject:AddBindingTags ``

Теги

Результат — `` void ``.

Категория — Sequencer Editor.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodes `` | `` TArray<FSequencerViewModelScriptingStruct> `` | out, reference, const | — |
| `` TagNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/Sequencer.SequencerModuleOutlinerScriptingObject:AddBindingTags ``

## `` SequencerModuleOutlinerScriptingObject:GetBindingTags ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Категория — Sequencer Editor.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNode `` | `` FSequencerViewModelScriptingStruct `` | — | — |

`` /Script/Sequencer.SequencerModuleOutlinerScriptingObject:GetBindingTags ``

## `` SequencerModuleOutlinerScriptingObject:GetNextKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` FFrameNumber ``.

Категория — Sequencer Editor.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodes `` | `` TArray<FSequencerViewModelScriptingStruct> `` | out, reference, const | — |
| `` FrameNumber `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` bAllowLoop `` | `` bool `` | — | `` true `` |

`` /Script/Sequencer.SequencerModuleOutlinerScriptingObject:GetNextKey ``

## `` SequencerModuleOutlinerScriptingObject:GetPreviousKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` FFrameNumber ``.

Категория — Sequencer Editor.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodes `` | `` TArray<FSequencerViewModelScriptingStruct> `` | out, reference, const | — |
| `` FrameNumber `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` bAllowLoop `` | `` bool `` | — | `` true `` |

`` /Script/Sequencer.SequencerModuleOutlinerScriptingObject:GetPreviousKey ``

## `` SequencerModuleOutlinerScriptingObject:GetSections ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<UMovieSceneSection*> ``.

Категория — Sequencer Editor.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodes `` | `` TArray<FSequencerViewModelScriptingStruct> `` | out, reference, const | — |

`` /Script/Sequencer.SequencerModuleOutlinerScriptingObject:GetSections ``

## `` SequencerModuleOutlinerScriptingObject:RemoveBindingTags ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Sequencer Editor.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNodes `` | `` TArray<FSequencerViewModelScriptingStruct> `` | out, reference, const | — |
| `` TagNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/Sequencer.SequencerModuleOutlinerScriptingObject:RemoveBindingTags ``

## `` SequencerModuleScriptingLayer:GetOutliner ``

Извлечь структуру

Результат — `` USequencerModuleOutlinerScriptingObject* ``.

Категория — Level Sequence Editor.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/Sequencer.SequencerModuleScriptingLayer:GetOutliner ``

## `` SequencerSettings:ShouldShowThumbnailCaptureSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Static, Protected.

`` /Script/Sequencer.SequencerSettings:ShouldShowThumbnailCaptureSettings ``

