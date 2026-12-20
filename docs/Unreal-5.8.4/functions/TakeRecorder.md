# TakeRecorder

[Все модули](README.md)

## `` OnTakeRecorderCancelled__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate.

`` /Script/TakeRecorder.OnTakeRecorderCancelled__DelegateSignature ``

## `` OnTakeRecorderFinished__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequenceAsset `` | `` ULevelSequence* `` | — | — |

`` /Script/TakeRecorder.OnTakeRecorderFinished__DelegateSignature ``

## `` OnTakeRecorderMarkedFrameAdded__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MarkedFrame `` | `` FMovieSceneMarkedFrame `` | out, reference, const | — |

`` /Script/TakeRecorder.OnTakeRecorderMarkedFrameAdded__DelegateSignature ``

## `` OnTakeRecorderPanelChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate.

`` /Script/TakeRecorder.OnTakeRecorderPanelChanged__DelegateSignature ``

## `` OnTakeRecorderPreInitialize__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate.

`` /Script/TakeRecorder.OnTakeRecorderPreInitialize__DelegateSignature ``

## `` OnTakeRecorderSourceAddedDynamic__DelegateSignature ``

Dynamic delegates for source modification. These are reproductions of static ones declared under UTakeRecorderSource.
We do this so we can successfully leverage static delegates within the TakesCore module, firing when any change is made for
any source owner. We define new ones here so they can be blueprint assignable.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Source `` | `` UTakeRecorderSource* `` | — | — |

`` /Script/TakeRecorder.OnTakeRecorderSourceAddedDynamic__DelegateSignature ``

## `` OnTakeRecorderSourceModifiedDynamic__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Source `` | `` UTakeRecorderSource* `` | — | — |

`` /Script/TakeRecorder.OnTakeRecorderSourceModifiedDynamic__DelegateSignature ``

## `` OnTakeRecorderSourceRemovedDynamic__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Source `` | `` UTakeRecorderSource* `` | — | — |

`` /Script/TakeRecorder.OnTakeRecorderSourceRemovedDynamic__DelegateSignature ``

## `` OnTakeRecorderStarted__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate.

`` /Script/TakeRecorder.OnTakeRecorderStarted__DelegateSignature ``

## `` OnTakeRecorderStopped__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate.

`` /Script/TakeRecorder.OnTakeRecorderStopped__DelegateSignature ``

## `` PendingTakeCleared__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/TakeRecorder.PendingTakeCleared__DelegateSignature ``

## `` TakeRecorder:GetCountdownSeconds ``

Доступ к количеству секунд, оставшихся до начала этой записи

Результат — `` float ``.

Категория — Take Recorder.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorder:GetCountdownSeconds ``

## `` TakeRecorder:GetSequence ``

Выполнить доступ к ресурсу последовательности, в который этот регистратор осуществляет запись

Результат — `` ULevelSequence* ``.

Категория — Take Recorder.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorder:GetSequence ``

## `` TakeRecorder:GetState ``

Получить текущее состояние этого регистратора

Результат — `` ETakeRecorderState ``.

Категория — Take Recorder.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorder:GetState ``

## `` TakeRecorder:SetCountdown ``

Задаёт текущее время обратного отсчёта в секундах.

Результат — `` void ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSeconds `` | `` float `` | — | — |

`` /Script/TakeRecorder.TakeRecorder:SetCountdown ``

## `` TakeRecorderBlueprintLibrary:CancelRecording ``

Отменить запись при наличии в настоящее время активного регистратора

Результат — `` void ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/TakeRecorder.TakeRecorderBlueprintLibrary:CancelRecording ``

## `` TakeRecorderBlueprintLibrary:GetActiveRecorder ``

Извлечь активный в настоящее время регистратор или установить значение None, если ни один из регистраторов не активен

Результат — `` UTakeRecorder* ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/TakeRecorder.TakeRecorderBlueprintLibrary:GetActiveRecorder ``

## `` TakeRecorderBlueprintLibrary:GetDefaultParameters ``

Получить настройки регистратора по умолчанию в соответствии с настройками проекта и пользователя

Результат — `` FTakeRecorderParameters ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/TakeRecorder.TakeRecorderBlueprintLibrary:GetDefaultParameters ``

## `` TakeRecorderBlueprintLibrary:GetTakeRecorderPanel ``

Получить панель регистратора открытого в настоящее время дубля, если таковой открыт

Результат — `` UTakeRecorderPanel* ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/TakeRecorder.TakeRecorderBlueprintLibrary:GetTakeRecorderPanel ``

## `` TakeRecorderBlueprintLibrary:IsRecording ``

Проверить активность записи

Результат — `` bool ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/TakeRecorder.TakeRecorderBlueprintLibrary:IsRecording ``

## `` TakeRecorderBlueprintLibrary:IsTakeRecorderEnabled ``

Включённое состояние источника записи дублей в сборке

Результат — `` bool ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/TakeRecorder.TakeRecorderBlueprintLibrary:IsTakeRecorderEnabled ``

## `` TakeRecorderBlueprintLibrary:OpenTakeRecorderPanel ``

Получить панель регистратора дубля, открытого в настоящее время (если таковой открыт); в противном случае открывается новый

Результат — `` UTakeRecorderPanel* ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/TakeRecorder.TakeRecorderBlueprintLibrary:OpenTakeRecorderPanel ``

## `` TakeRecorderBlueprintLibrary:SetDefaultParameters ``

Задать настройки регистратора по умолчанию

Результат — `` void ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DefaultParameters `` | `` FTakeRecorderParameters `` | out, reference, const | — |

`` /Script/TakeRecorder.TakeRecorderBlueprintLibrary:SetDefaultParameters ``

## `` TakeRecorderBlueprintLibrary:SetOnTakeRecorderCancelled ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OnTakeRecorderCancelled `` | `` FOnTakeRecorderCancelled `` | — | — |

`` /Script/TakeRecorder.TakeRecorderBlueprintLibrary:SetOnTakeRecorderCancelled ``

## `` TakeRecorderBlueprintLibrary:SetOnTakeRecorderFinished ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OnTakeRecorderFinished `` | `` FOnTakeRecorderFinished `` | — | — |

`` /Script/TakeRecorder.TakeRecorderBlueprintLibrary:SetOnTakeRecorderFinished ``

## `` TakeRecorderBlueprintLibrary:SetOnTakeRecorderMarkedFrameAdded ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OnTakeRecorderMarkedFrameAdded `` | `` FOnTakeRecorderMarkedFrameAdded `` | — | — |

`` /Script/TakeRecorder.TakeRecorderBlueprintLibrary:SetOnTakeRecorderMarkedFrameAdded ``

## `` TakeRecorderBlueprintLibrary:SetOnTakeRecorderPanelChanged ``

Вызывается при создании или уничтожении панели дублей.

Результат — `` void ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OnTakeRecorderPanelChanged `` | `` FOnTakeRecorderPanelChanged `` | — | — |

`` /Script/TakeRecorder.TakeRecorderBlueprintLibrary:SetOnTakeRecorderPanelChanged ``

## `` TakeRecorderBlueprintLibrary:SetOnTakeRecorderPreInitialize ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OnTakeRecorderPreInitialize `` | `` FOnTakeRecorderPreInitialize `` | — | — |

`` /Script/TakeRecorder.TakeRecorderBlueprintLibrary:SetOnTakeRecorderPreInitialize ``

## `` TakeRecorderBlueprintLibrary:SetOnTakeRecorderStarted ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OnTakeRecorderStarted `` | `` FOnTakeRecorderStarted `` | — | — |

`` /Script/TakeRecorder.TakeRecorderBlueprintLibrary:SetOnTakeRecorderStarted ``

## `` TakeRecorderBlueprintLibrary:SetOnTakeRecorderStopped ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OnTakeRecorderStopped `` | `` FOnTakeRecorderStopped `` | — | — |

`` /Script/TakeRecorder.TakeRecorderBlueprintLibrary:SetOnTakeRecorderStopped ``

## `` TakeRecorderBlueprintLibrary:StartRecording ``

Начать новую запись с использованием указанных параметров. Запись не начнётся, если она уже идёт

@param LevelSequence         Основной видеоряд, используемый для записи. Будет воспроизводиться во время записи и дублироваться для создания начальной точки итогового ресурса.
@param Sources               Источники для записи
@param MetaData              Метаданные этой записи, которые будут дублироваться в итоговый видеоряд
@param Parameters            Настраиваемые параметры для этого экземпляра регистратора
@return Возвращает регистратор, выполнивший запись, или "Нет", если не удалось начать запись

Результат — `` UTakeRecorder* ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` Sources `` | `` UTakeRecorderSources* `` | — | — |
| `` MetaData `` | `` UTakeMetaData* `` | — | — |
| `` Parameters `` | `` FTakeRecorderParameters `` | out, reference, const | — |

`` /Script/TakeRecorder.TakeRecorderBlueprintLibrary:StartRecording ``

## `` TakeRecorderBlueprintLibrary:StopRecording ``

Остановить запись при наличии в настоящее время активного регистратора

Результат — `` void ``.

Категория — Take Recorder.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/TakeRecorder.TakeRecorderBlueprintLibrary:StopRecording ``

## `` TakeRecorderCancelled__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/TakeRecorder.TakeRecorderCancelled__DelegateSignature ``

## `` TakeRecorderFinished__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequenceAsset `` | `` ULevelSequence* `` | — | — |

`` /Script/TakeRecorder.TakeRecorderFinished__DelegateSignature ``

## `` TakeRecorderInitialized__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/TakeRecorder.TakeRecorderInitialized__DelegateSignature ``

## `` TakeRecorderMarkedFrameAdded__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MarkedFrame `` | `` FMovieSceneMarkedFrame `` | out, reference, const | — |

`` /Script/TakeRecorder.TakeRecorderMarkedFrameAdded__DelegateSignature ``

## `` TakeRecorderPanel:CanStartRecording ``

Готовность панели к началу записи

Результат — `` bool ``.

Категория — Take Recorder|Panel.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutErrorText `` | `` FText `` | out | — |

`` /Script/TakeRecorder.TakeRecorderPanel:CanStartRecording ``

## `` TakeRecorderPanel:ClearPendingTake ``

Очистить видеоряд с неподтверждённым дублем

Результат — `` void ``.

Категория — Take Recorder|Panel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/TakeRecorder.TakeRecorderPanel:ClearPendingTake ``

## `` TakeRecorderPanel:GetFrameRate ``

Выполнить доступ к частоте кадров этого дубля

Результат — `` FFrameRate ``.

Категория — Take Recorder|Panel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderPanel:GetFrameRate ``

## `` TakeRecorderPanel:GetLastRecordedLevelSequence ``

Доступ к последнему записанному видеоряду

Результат — `` ULevelSequence* ``.

Категория — Take Recorder|Panel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderPanel:GetLastRecordedLevelSequence ``

## `` TakeRecorderPanel:GetLevelSequence ``

Открыть видеоряд с этим дублем

Результат — `` ULevelSequence* ``.

Категория — Take Recorder|Panel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderPanel:GetLevelSequence ``

## `` TakeRecorderPanel:GetMode ``

Получить режим, в котором в настоящее время находится панель

Результат — `` ETakeRecorderPanelMode ``.

Категория — Take Recorder|Panel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderPanel:GetMode ``

## `` TakeRecorderPanel:GetSources ``

Получить доступ к источникам, которые будут (или были) использованы для записи этого дубля

Результат — `` UTakeRecorderSources* ``.

Категория — Take Recorder|Panel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderPanel:GetSources ``

## `` TakeRecorderPanel:GetTakeMetaData ``

Выполнить доступ к метаданным этого дубля

Результат — `` UTakeMetaData* ``.

Категория — Take Recorder|Panel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderPanel:GetTakeMetaData ``

## `` TakeRecorderPanel:SetFrameRate ``

Задать частоту кадров этого дубля

Результат — `` void ``.

Категория — Take Recorder|Panel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFrameRate `` | `` FFrameRate `` | — | — |

`` /Script/TakeRecorder.TakeRecorderPanel:SetFrameRate ``

## `` TakeRecorderPanel:SetFrameRateFromTimecode ``

Задать, если частота кадров устанавливается на основе частоты кадров временного кода

Результат — `` void ``.

Категория — Take Recorder|Panel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInFromTimecode `` | `` bool `` | — | — |

`` /Script/TakeRecorder.TakeRecorderPanel:SetFrameRateFromTimecode ``

## `` TakeRecorderPanel:SetupForEditing ``

Настроить эту панель в качестве редактора для ресурса готовой настройки указанного дубля.

Результат — `` void ``.

Категория — Take Recorder|Panel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TakePreset `` | `` UTakePreset* `` | — | — |

`` /Script/TakeRecorder.TakeRecorderPanel:SetupForEditing ``

## `` TakeRecorderPanel:SetupForRecordingInto_LevelSequence ``

Настроить эту панель для готовности начать запись с использованием ресурса последовательности
уровня для записи в него.

Результат — `` void ``.

Категория — Take Recorder|Panel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequenceAsset `` | `` ULevelSequence* `` | — | — |

`` /Script/TakeRecorder.TakeRecorderPanel:SetupForRecordingInto_LevelSequence ``

## `` TakeRecorderPanel:SetupForRecording_LevelSequence ``

Настроить эту панель для готовности начать запись с использованием ресурса последовательности
уровня в качестве шаблона записи.

Результат — `` void ``.

Категория — Take Recorder|Panel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequenceAsset `` | `` ULevelSequence* `` | — | — |

`` /Script/TakeRecorder.TakeRecorderPanel:SetupForRecording_LevelSequence ``

## `` TakeRecorderPanel:SetupForRecording_TakePreset ``

Настроить эту панель для готовности начать запись с использованием готовой настройки указанного
дубля в качестве шаблона записи.

Результат — `` void ``.

Категория — Take Recorder|Panel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TakePresetAsset `` | `` UTakePreset* `` | — | — |

`` /Script/TakeRecorder.TakeRecorderPanel:SetupForRecording_TakePreset ``

## `` TakeRecorderPanel:SetupForViewing ``

Настроить эту панель в качестве средства просмотра ранее записанного дубля.

Результат — `` void ``.

Категория — Take Recorder|Panel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequenceAsset `` | `` ULevelSequence* `` | — | — |

`` /Script/TakeRecorder.TakeRecorderPanel:SetupForViewing ``

## `` TakeRecorderPanel:StartRecording ``

Начать запись с текущего дубля

Результат — `` void ``.

Категория — Take Recorder|Panel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

`` /Script/TakeRecorder.TakeRecorderPanel:StartRecording ``

## `` TakeRecorderPanel:StopRecording ``

Остановить запись с текущего дубля

Результат — `` void ``.

Категория — Take Recorder|Panel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

`` /Script/TakeRecorder.TakeRecorderPanel:StopRecording ``

## `` TakeRecorderPreInitialize__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/TakeRecorder.TakeRecorderPreInitialize__DelegateSignature ``

## `` TakeRecorderSlateChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Slate `` | `` FString `` | — | — |
| `` TakeMetaData `` | `` UTakeMetaData* `` | — | — |

`` /Script/TakeRecorder.TakeRecorderSlateChanged__DelegateSignature ``

## `` TakeRecorderStarted__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/TakeRecorder.TakeRecorderStarted__DelegateSignature ``

## `` TakeRecorderStopped__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/TakeRecorder.TakeRecorderStopped__DelegateSignature ``

## `` TakeRecorderSubsystem:AddSource ``

Добавить источник с учётом класса источника.

Результат — `` UTakeRecorderSource* ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSourceClass `` | `` TSubclassOf<UTakeRecorderSource> `` | const | — |

`` /Script/TakeRecorder.TakeRecorderSubsystem:AddSource ``

## `` TakeRecorderSubsystem:AddSourceForActor ``

Добавить актор в качестве источника.

@param InActor Актор, который нужно добавить к источникам. При этом сюда могут входить ALevelSequenceActors.
@param bReduceKeys Включение/отключение уменьшения опорных кадров во всех зарегистрированных источниках
@param bShowProgress Включение/выключение диалогового окна с ходом выполнения завершающей обработки потенциально медленных частей дубля

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InActor `` | `` AActor* `` | — | — |
| `` bReduceKeys `` | `` bool `` | — | `` true `` |
| `` bShowProgress `` | `` bool `` | — | `` true `` |

`` /Script/TakeRecorder.TakeRecorderSubsystem:AddSourceForActor ``

## `` TakeRecorderSubsystem:CanReviewLastRecording ``

Проверить последнюю запись?

Результат — `` bool ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderSubsystem:CanReviewLastRecording ``

## `` TakeRecorderSubsystem:CancelRecording ``

Отмена ведущейся записи.

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bShowConfirmMessage `` | `` bool `` | — | `` true `` |

`` /Script/TakeRecorder.TakeRecorderSubsystem:CancelRecording ``

## `` TakeRecorderSubsystem:ClearPendingTake ``

Очищает ожидающий дубль.

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/TakeRecorder.TakeRecorderSubsystem:ClearPendingTake ``

## `` TakeRecorderSubsystem:ClearSources ``

Удаление всех источников из текущей последовательности.

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/TakeRecorder.TakeRecorderSubsystem:ClearSources ``

## `` TakeRecorderSubsystem:GetAdditionalSettings ``

Получить объекты дополнительных настроек — например, устройство ввода звука для доступа к настройкам записи с микрофона.

Результат — `` UObject* ``.

Категория — TakeRecorder.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SettingsType `` | `` TSubclassOf<UObject> `` | — | — |

`` /Script/TakeRecorder.TakeRecorderSubsystem:GetAdditionalSettings ``

## `` TakeRecorderSubsystem:GetAllSourcesCopy ``

Извлекает копию списка записываемых источников. Предназначено для схем, в которых невозможно
использовать TArrayView.
НЕ ИЗМЕНЯЙТЕ ЭТОТ МАССИВ, все изменения будут потеряны.

Результат — `` TArray<UTakeRecorderSource*> ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderSubsystem:GetAllSourcesCopy ``

## `` TakeRecorderSubsystem:GetFrameRate ``

Обратиться к частоте кадров этого дубля

Результат — `` FFrameRate ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderSubsystem:GetFrameRate ``

## `` TakeRecorderSubsystem:GetGlobalRecordSettings ``

Получить настройки глобального регистратора дублей.

Результат — `` FTakeRecorderParameters ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderSubsystem:GetGlobalRecordSettings ``

## `` TakeRecorderSubsystem:GetLastRecordedLevelSequence ``

Получить последний записанный видеоряд, если он существует.

Результат — `` ULevelSequence* ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderSubsystem:GetLastRecordedLevelSequence ``

## `` TakeRecorderSubsystem:GetLevelSequence ``

Вернуть видеоряд, который мы используем.

Результат — `` ULevelSequence* ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderSubsystem:GetLevelSequence ``

## `` TakeRecorderSubsystem:GetNextTakeNumber ``

Рассчитать номер следующего дубля с монтажным кадром.

Результат — `` int32 ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSlate `` | `` FString `` | — | — |

`` /Script/TakeRecorder.TakeRecorderSubsystem:GetNextTakeNumber ``

## `` TakeRecorderSubsystem:GetNumberOfTakes ``

Найти и текущее максимальное значение дубля, и общее количество дублей для указанного монтажного кадра.

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSlate `` | `` FString `` | — | — |
| `` OutMaxTake `` | `` int32 `` | out | — |
| `` OutNumTakes `` | `` int32 `` | out | — |

`` /Script/TakeRecorder.TakeRecorderSubsystem:GetNumberOfTakes ``

## `` TakeRecorderSubsystem:GetPendingTake ``

Получить ожидающий дубль. Может иметь значение null.

Результат — `` UTakePreset* ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderSubsystem:GetPendingTake ``

## `` TakeRecorderSubsystem:GetPresetTargetRecordClass ``

Получить целевой класс записи предустановки дубля.

Результат — `` UClass* ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderSubsystem:GetPresetTargetRecordClass ``

## `` TakeRecorderSubsystem:GetSlates ``

Получить все монтажные кадры.
@param InPackagePath [Необязательный элемент] Ограничить поиск конкретной папкой, рекурсивно.

Результат — `` TArray<FAssetData> ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPackagePath `` | `` FName `` | — | `` None `` |

`` /Script/TakeRecorder.TakeRecorderSubsystem:GetSlates ``

## `` TakeRecorderSubsystem:GetSourceActor ``

Получить актор из источника, если применимо.

Результат — `` AActor* ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSource `` | `` UTakeRecorderSource* `` | — | — |

`` /Script/TakeRecorder.TakeRecorderSubsystem:GetSourceActor ``

## `` TakeRecorderSubsystem:GetSourceByClass ``

Получить первый источник заданного класса.

Результат — `` UTakeRecorderSource* ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSourceClass `` | `` TSubclassOf<UTakeRecorderSource> `` | const | — |

`` /Script/TakeRecorder.TakeRecorderSubsystem:GetSourceByClass ``

## `` TakeRecorderSubsystem:GetSourceRecordSettings ``

Получить объекты дополнительных настроек из источника.

Результат — `` TArray<UObject*> ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSource `` | `` UTakeRecorderSource* `` | — | — |

`` /Script/TakeRecorder.TakeRecorderSubsystem:GetSourceRecordSettings ``

## `` TakeRecorderSubsystem:GetSources ``

Получить источники.

Результат — `` UTakeRecorderSources* ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderSubsystem:GetSources ``

## `` TakeRecorderSubsystem:GetState ``

Получить текущее состояние регистратора дублей.

Результат — `` ETakeRecorderState ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderSubsystem:GetState ``

## `` TakeRecorderSubsystem:GetTakeMetaData ``

Получить текущие метаданные.

Результат — `` UTakeMetaData* ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderSubsystem:GetTakeMetaData ``

## `` TakeRecorderSubsystem:GetTakeRecorderMode ``

Текущий режим регистратора дублей.

Результат — `` ETakeRecorderMode ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderSubsystem:GetTakeRecorderMode ``

## `` TakeRecorderSubsystem:IncrementTakeNumber ``

Рассчитать и применить следующий номер дубля.

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/TakeRecorder.TakeRecorderSubsystem:IncrementTakeNumber ``

## `` TakeRecorderSubsystem:IsRecording ``

Если Регистратор дублей ведёт запись.

Результат — `` bool ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderSubsystem:IsRecording ``

## `` TakeRecorderSubsystem:IsRecordingUsingExistingSequence ``

Если мы используем существующую последовательность в качестве основы или записываем в существующую.

Результат — `` bool ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderSubsystem:IsRecordingUsingExistingSequence ``

## `` TakeRecorderSubsystem:IsReviewing ``

Если Регистратор дублей ведёт проверку.

Результат — `` bool ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TakeRecorder.TakeRecorderSubsystem:IsReviewing ``

## `` TakeRecorderSubsystem:MarkFrame ``

Пометить текущий кадр.

Результат — `` bool ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/TakeRecorder.TakeRecorderSubsystem:MarkFrame ``

## `` TakeRecorderSubsystem:RemoveActorFromSources ``

Удалить актор из доступных источников.

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InActor `` | `` AActor* `` | — | — |

`` /Script/TakeRecorder.TakeRecorderSubsystem:RemoveActorFromSources ``

## `` TakeRecorderSubsystem:RemoveSource ``

Удалить заданный источник.

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSource `` | `` UTakeRecorderSource* `` | — | — |

`` /Script/TakeRecorder.TakeRecorderSubsystem:RemoveSource ``

## `` TakeRecorderSubsystem:ResetToPendingTake ``

Сбросить до ожидающего дубля

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/TakeRecorder.TakeRecorderSubsystem:ResetToPendingTake ``

## `` TakeRecorderSubsystem:RevertChanges ``

Отменяет любые изменения, восстанавливающие источник заготовки.

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/TakeRecorder.TakeRecorderSubsystem:RevertChanges ``

## `` TakeRecorderSubsystem:ReviewLastRecording ``

Передать последнюю запись, если она существует.
@return Возвращает true, если проверка возможна, false — если нет записи для проверки.

Результат — `` bool ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/TakeRecorder.TakeRecorderSubsystem:ReviewLastRecording ``

## `` TakeRecorderSubsystem:SetFrameRate ``

Задать частоту кадров этого дубля

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFrameRate `` | `` FFrameRate `` | — | — |

`` /Script/TakeRecorder.TakeRecorderSubsystem:SetFrameRate ``

## `` TakeRecorderSubsystem:SetFrameRateFromTimecode ``

Задать, если частота кадров устанавливается на основе частоты кадров временного кода

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/TakeRecorder.TakeRecorderSubsystem:SetFrameRateFromTimecode ``

## `` TakeRecorderSubsystem:SetGlobalRecordSettings ``

Задать настройки глобального регистратора дублей.

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameters `` | `` FTakeRecorderParameters `` | out, reference, const | — |

`` /Script/TakeRecorder.TakeRecorderSubsystem:SetGlobalRecordSettings ``

## `` TakeRecorderSubsystem:SetPresetTargetRecordClass ``

Установить целевой класс записи предустановки дубля.

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InClass `` | `` TSubclassOf<ULevelSequence> `` | const | — |

`` /Script/TakeRecorder.TakeRecorderSubsystem:SetPresetTargetRecordClass ``

## `` TakeRecorderSubsystem:SetSequenceCountdown ``

Задаёт обратный отсчёт текущей последовательности.
@param InSeconds Время в секундах.

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSeconds `` | `` float `` | — | — |

`` /Script/TakeRecorder.TakeRecorderSubsystem:SetSequenceCountdown ``

## `` TakeRecorderSubsystem:SetSlateName ``

Задать название монтажного кадра напрямую.
@param InSlateName Новое название монтажного кадра.
@param bEmitChanged Определяет необходимость отправки события об изменении названия монтажного кадра.

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSlateName `` | `` FString `` | — | — |
| `` bEmitChanged `` | `` bool `` | — | `` true `` |

`` /Script/TakeRecorder.TakeRecorderSubsystem:SetSlateName ``

## `` TakeRecorderSubsystem:SetTakeNumber ``

Задать номер дубля напрямую.
@param InNewTakeNumber Новый номер дубля.
@param bEmitChanged Определяет необходимость отправки события об изменении номера дубля.

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewTakeNumber `` | `` int32 `` | — | — |
| `` bEmitChanged `` | `` bool `` | — | `` true `` |

`` /Script/TakeRecorder.TakeRecorderSubsystem:SetTakeNumber ``

## `` TakeRecorderSubsystem:SetTargetSequence ``

Предоставить данные последовательности для этого регистратора дублей. Также выполняет инициализацию подсистемы.
Следует вызывать до любого использования.

@param InData Параметры последовательности, взаимоисключающие. Могут все иметь нулевое значение.

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InData `` | `` FTakeRecorderSequenceParameters `` | out, reference, const | `` () `` |

`` /Script/TakeRecorder.TakeRecorderSubsystem:SetTargetSequence ``

## `` TakeRecorderSubsystem:StartRecording ``

Начать новую запись.
@param bOpenSequencer Определяет необходимость открытия Sequencer при запуске записи.
@param bShowErrorMessage Определяет необходимость выводить сообщение об ошибке при сбое.
@return Возвращает true, если запись успешно запущена.

Результат — `` bool ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bOpenSequencer `` | `` bool `` | — | `` true `` |
| `` bShowErrorMessage `` | `` bool `` | — | `` true `` |

`` /Script/TakeRecorder.TakeRecorderSubsystem:StartRecording ``

## `` TakeRecorderSubsystem:StopRecording ``

Остановить существующие записи.

Результат — `` void ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/TakeRecorder.TakeRecorderSubsystem:StopRecording ``

## `` TakeRecorderSubsystem:TryGetSequenceCountdown ``

Получить обратный отсчёт текущей последовательности.
@param OutValue Текущее значение обратного отсчёта.
@return Возвращает True, если выполняется последовательность обратного отсчёта, иначе false.

Результат — `` bool ``.

Категория — TakeRecorder.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutValue `` | `` float `` | out | — |

`` /Script/TakeRecorder.TakeRecorderSubsystem:TryGetSequenceCountdown ``

## `` TakeRecorderTakeNumberChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TakeNumber `` | `` int32 `` | — | — |
| `` TakeMetaData `` | `` UTakeMetaData* `` | — | — |

`` /Script/TakeRecorder.TakeRecorderTakeNumberChanged__DelegateSignature ``

