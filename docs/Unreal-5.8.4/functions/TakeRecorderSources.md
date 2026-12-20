# TakeRecorderSources

[Все модули](README.md)

## `` OnAudioInputDevicePropertyChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAudioInputDevice `` | `` FAudioInputDeviceProperty `` | out, reference, const | — |

`` /Script/TakeRecorderSources.OnAudioInputDevicePropertyChanged__DelegateSignature ``

## `` TakeRecorderActorSource:AddSourceForActor ``

Добавить источник регистратора дублей для заданного актора.

@param InActor Актор, к которому добавляется источник
@param InSources Источники, к которым добавляется актор
@return Добавленный источник или уже существующий источник с тем же актором

Результат — `` UTakeRecorderSource* ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InActor `` | `` AActor* `` | — | — |
| `` InSources `` | `` UTakeRecorderSources* `` | — | — |

`` /Script/TakeRecorderSources.TakeRecorderActorSource:AddSourceForActor ``

## `` TakeRecorderActorSource:GetAttachRecordBehaviour ``

Получить итоговое поведение записи прикреплений. При необходимости будет определено из настроек проекта.

Результат — `` ETakeRecorderAttachRecordBehaviour ``.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorderSources.TakeRecorderActorSource:GetAttachRecordBehaviour ``

## `` TakeRecorderActorSource:GetRecordParentHierarchy ``

Получить значение, указывающее, выполняется ли запись родительской иерархии. True, если итоговое поведение прикреплений равно ETakeRecorderAttachRecordBehaviour::Hierarchy.

Результат — `` bool ``.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorderSources.TakeRecorderActorSource:GetRecordParentHierarchy ``

## `` TakeRecorderActorSource:GetSourceActor ``

Получить целевой исходный актор.

Результат — `` TSoftObjectPtr<AActor> ``.

Категория — Take Recorder Actor Source.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorderSources.TakeRecorderActorSource:GetSourceActor ``

## `` TakeRecorderActorSource:RemoveActorFromSources ``

Удалить указанный актор из TakeRecorderSources.

@param InActor Актор, который нужно удалить из источников
@param InSources Источники, из которых нужно удалить актор

Результат — `` void ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InActor `` | `` AActor* `` | — | — |
| `` InSources `` | `` UTakeRecorderSources* `` | — | — |

`` /Script/TakeRecorderSources.TakeRecorderActorSource:RemoveActorFromSources ``

## `` TakeRecorderActorSource:SetAttachRecordBehaviour ``

Задать текущее поведение записи прикреплений.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAttachRecordBehaviour `` | `` ETakeRecorderAttachRecordBehaviour `` | — | — |

`` /Script/TakeRecorderSources.TakeRecorderActorSource:SetAttachRecordBehaviour ``

## `` TakeRecorderActorSource:SetRecordParentHierarchy ``

Установить, должна ли записываться родительская иерархия. Устанавливает AttachRecordBehaviour.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bValue `` | `` bool `` | — | — |

`` /Script/TakeRecorderSources.TakeRecorderActorSource:SetRecordParentHierarchy ``

## `` TakeRecorderActorSource:SetSourceActor ``

Задать целевой актор, который будет записываться. Карта записанных свойств сбрасывается до значений по умолчанию.

Результат — `` void ``.

Категория — Take Recorder Actor Source.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTarget `` | `` TSoftObjectPtr<AActor> `` | — | — |

`` /Script/TakeRecorderSources.TakeRecorderActorSource:SetSourceActor ``

## `` TakeRecorderMicrophoneAudioManager:EnumerateAudioDevices ``

Перечисляет аудиоустройства, доступные на текущем устройстве

Результат — `` void ``.

Категория — Take Recorder|Microphone Audio.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InForceRefresh `` | `` bool `` | — | `` false `` |

`` /Script/TakeRecorderSources.TakeRecorderMicrophoneAudioManager:EnumerateAudioDevices ``

## `` TakeRecorderMicrophoneAudioManager:GetAudioInputDevice ``

Возвращает текущие заданные параметры устройства ввода звука (идентификатор устройства, размер буфера, флаг устройства по умолчанию, кэшированный список устройств).

Результат — `` FAudioInputDeviceProperty ``.

Категория — Take Recorder|Microphone Audio.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorderSources.TakeRecorderMicrophoneAudioManager:GetAudioInputDevice ``

## `` TakeRecorderMicrophoneAudioManager:GetDeviceChannelCount ``

Возвращает количество входных каналов для выбранного в данный момент аудиоустройства

Результат — `` int32 ``.

Категория — Take Recorder|Microphone Audio.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/TakeRecorderSources.TakeRecorderMicrophoneAudioManager:GetDeviceChannelCount ``

## `` TakeRecorderMicrophoneAudioManager:SetAudioInputDevice ``

Задаёт настройки устройства ввода звука и уведомляет зависимые объекты — транслирует OnNotifySourcesOfDeviceChange (чтобы
каждый источник микрофона переопределил свой канал) и OnAudioInputDeviceChanged (чтобы обновились настройки интерфейса).
Сохраняет конфигурацию при вызове для CDO (канонического экземпляра, возвращаемого GetMutableDefault<>).

Результат — `` void ``.

Категория — Take Recorder|Microphone Audio.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAudioInputDevice `` | `` FAudioInputDeviceProperty `` | out, reference, const | — |

`` /Script/TakeRecorderSources.TakeRecorderMicrophoneAudioManager:SetAudioInputDevice ``

