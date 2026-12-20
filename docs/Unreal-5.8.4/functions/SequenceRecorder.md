# SequenceRecorder

[Все модули](README.md)

## `` SequenceRecorderBlueprintLibrary:IsRecordingSequence ``

Записываем ли мы в настоящее время последовательность

Результат — `` bool ``.

Категория — Sequence Recording.

Флаги — Final, RequiredAPI, Native, Static, Private, BlueprintCallable, BlueprintPure.

`` /Script/SequenceRecorder.SequenceRecorderBlueprintLibrary:IsRecordingSequence ``

## `` SequenceRecorderBlueprintLibrary:StartRecordingSequence ``

Начать запись переданных акторов в видеоряд.
@param       ActorsToRecord  Акторы для записи

Результат — `` void ``.

Категория — Sequence Recording.

Флаги — Final, RequiredAPI, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorsToRecord `` | `` TArray<AActor*> `` | out, reference, const | — |

`` /Script/SequenceRecorder.SequenceRecorderBlueprintLibrary:StartRecordingSequence ``

## `` SequenceRecorderBlueprintLibrary:StopRecordingSequence ``

Остановить запись текущей последовательности, если таковая имеется

Результат — `` void ``.

Категория — Sequence Recording.

Флаги — Final, RequiredAPI, Native, Static, Private, BlueprintCallable.

`` /Script/SequenceRecorder.SequenceRecorderBlueprintLibrary:StopRecordingSequence ``

