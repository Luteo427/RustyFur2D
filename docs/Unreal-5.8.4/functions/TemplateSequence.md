# TemplateSequence

[Все модули](README.md)

## `` SequenceCameraShakeTestUtil:GetCameraCachePOV ``

В метаданных движка назначение этой функции не описано.

Результат — `` FMinimalViewInfo ``.

Категория — Test.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |

`` /Script/TemplateSequence.SequenceCameraShakeTestUtil:GetCameraCachePOV ``

## `` SequenceCameraShakeTestUtil:GetLastFrameCameraCachePOV ``

В метаданных движка назначение этой функции не описано.

Результат — `` FMinimalViewInfo ``.

Категория — Test.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |

`` /Script/TemplateSequence.SequenceCameraShakeTestUtil:GetLastFrameCameraCachePOV ``

## `` SequenceCameraShakeTestUtil:GetPostProcessBlendCache ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Test.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerController `` | `` APlayerController* `` | — | — |
| `` PPIndex `` | `` int32 `` | — | — |
| `` OutPPSettings `` | `` FPostProcessSettings `` | out | — |
| `` OutPPBlendWeight `` | `` float `` | out | — |

`` /Script/TemplateSequence.SequenceCameraShakeTestUtil:GetPostProcessBlendCache ``

## `` TemplateSequenceActor:GetSequence ``

Получить последовательность шаблонов, которую воспроизводит этот актор.

@return последовательность шаблонов или значение nullptr, если она не назначена или не может быть загружена

Результат — `` UTemplateSequence* ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TemplateSequence.TemplateSequenceActor:GetSequence ``

## `` TemplateSequenceActor:GetSequencePlayer ``

Получить плеер последовательности актора или nullptr, если он ещё не инициализирован.

Результат — `` UTemplateSequencePlayer* ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TemplateSequence.TemplateSequenceActor:GetSequencePlayer ``

## `` TemplateSequenceActor:LoadSequence ``

Получить последовательность шаблонов, которую воспроизводит этот актор.

@return последовательность шаблонов или значение nullptr, если она не назначена или не может быть загружена

Результат — `` UTemplateSequence* ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TemplateSequence.TemplateSequenceActor:LoadSequence ``

## `` TemplateSequenceActor:SetBinding ``

Установить актора для воспроизведения последовательности шаблона посредством настройки переопределения связей корневого объекта последовательности
шаблона.

Результат — `` void ``.

Категория — Sequencer|Player|Bindings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` bOverridesDefault `` | `` bool `` | — | `` true `` |

`` /Script/TemplateSequence.TemplateSequenceActor:SetBinding ``

## `` TemplateSequenceActor:SetSequence ``

Установить последовательность шаблонов, которую воспроизводит этот актор.

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` UTemplateSequence* `` | — | — |

`` /Script/TemplateSequence.TemplateSequenceActor:SetSequence ``

## `` TemplateSequencePlayer:CreateTemplateSequencePlayer ``

В метаданных движка назначение этой функции не описано.

Результат — `` UTemplateSequencePlayer* ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` TemplateSequence `` | `` UTemplateSequence* `` | — | — |
| `` Settings `` | `` FMovieSceneSequencePlaybackSettings `` | — | — |
| `` OutActor `` | `` ATemplateSequenceActor* `` | out | — |

`` /Script/TemplateSequence.TemplateSequencePlayer:CreateTemplateSequencePlayer ``

