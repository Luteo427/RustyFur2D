# MovieSceneTracks

[Все модули](README.md)

## `` MovieScene3DConstraintSection:GetConstraintBindingID ``

Получает привязку ограничения для этой секции ограничения

Результат — `` FMovieSceneObjectBindingID ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieScene3DConstraintSection:GetConstraintBindingID ``

## `` MovieScene3DConstraintSection:SetConstraintBindingID ``

Задаёт привязку ограничения для этой секции ограничения

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InConstraintBindingID `` | `` FMovieSceneObjectBindingID `` | out, reference, const | — |

`` /Script/MovieSceneTracks.MovieScene3DConstraintSection:SetConstraintBindingID ``

## `` MovieSceneActorPredictionFailure__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/MovieSceneTracks.MovieSceneActorPredictionFailure__DelegateSignature ``

## `` MovieSceneActorPredictionResult__DelegateSignature ``

namespace UE

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PredictedTransform `` | `` FTransform `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneActorPredictionResult__DelegateSignature ``

## `` MovieSceneAsyncAction_SequencePrediction:PredictLocalTransformAtFrame ``

Инициировать асинхронный прогноз для локального преобразования указанного компонента в указанное время в пределах последовательности.
Изменения прикрепления между текущим временем последовательности и прогнозным требованием не учитываются.
Вызов этой функции для остановленного проигрывателя последовательности не определён.

@param Player          Активный в настоящий момент проигрыватель последовательности, используемый для прогнозирования преобразования.
@param TargetComponent Компонент, для которого выполняется прогнозирование преобразования мира.
@param FrameTime      Время кадра, в которое выполняется прогнозирование при частоте отображения последовательности.
@return Объект асинхронного прогноза, содержащий делегаты результата и ошибки.

Результат — `` UMovieSceneAsyncAction_SequencePrediction* ``.

Категория — Cinematics.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Player `` | `` UMovieSceneSequencePlayer* `` | — | — |
| `` TargetComponent `` | `` USceneComponent* `` | — | — |
| `` FrameTime `` | `` FFrameTime `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneAsyncAction_SequencePrediction:PredictLocalTransformAtFrame ``

## `` MovieSceneAsyncAction_SequencePrediction:PredictLocalTransformAtTime ``

Инициировать асинхронный прогноз для локального преобразования указанного компонента в указанное время в пределах последовательности.
Изменения прикрепления между текущим временем последовательности и прогнозным требованием не учитываются.
Вызов этой функции для остановленного проигрывателя последовательности не определён.

@param Player          Активный воспроизводящийся проигрыватель последовательности, используемый для прогнозирования преобразования.
@param TargetComponent Компонент, для которого выполняется прогнозирование преобразования мира.
@param TimeInSeconds   Время в пределах последовательности, в которое выполняется прогнозирование преобразования.
@return Объект асинхронного прогноза, содержащий делегаты результата и ошибки.

Результат — `` UMovieSceneAsyncAction_SequencePrediction* ``.

Категория — Cinematics.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Player `` | `` UMovieSceneSequencePlayer* `` | — | — |
| `` TargetComponent `` | `` USceneComponent* `` | — | — |
| `` TimeInSeconds `` | `` float `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneAsyncAction_SequencePrediction:PredictLocalTransformAtTime ``

## `` MovieSceneAsyncAction_SequencePrediction:PredictWorldTransformAtFrame ``

Инициировать асинхронный прогноз для преобразования указанного компонента в пределах мира в указанное время в пределах последовательности.
Изменения прикрепления между текущим временем последовательности и прогнозным требованием не учитываются.
Вызов этой функции для остановленного проигрывателя последовательности не определён.

@param Player          Активный в настоящий момент проигрыватель последовательности, используемый для прогнозирования преобразования.
@param TargetComponent Компонент, для которого выполняется прогнозирование преобразования мира.
@param FrameTime      Время кадра, в которое выполняется прогнозирование при частоте отображения последовательности.
@return Объект асинхронного прогноза, содержащий делегаты результата и ошибки.

Результат — `` UMovieSceneAsyncAction_SequencePrediction* ``.

Категория — Cinematics.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Player `` | `` UMovieSceneSequencePlayer* `` | — | — |
| `` TargetComponent `` | `` USceneComponent* `` | — | — |
| `` FrameTime `` | `` FFrameTime `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneAsyncAction_SequencePrediction:PredictWorldTransformAtFrame ``

## `` MovieSceneAsyncAction_SequencePrediction:PredictWorldTransformAtTime ``

Инициировать асинхронный прогноз для преобразования указанного компонента в пределах мира в указанное время в пределах последовательности.
Изменения прикрепления между текущим временем последовательности и прогнозным требованием не учитываются.
Вызов этой функции для остановленного проигрывателя последовательности не определён.

@param Player          Активный воспроизводящийся проигрыватель последовательности, используемый для прогнозирования преобразования.
@param TargetComponent Компонент, для которого выполняется прогнозирование преобразования мира.
@param TimeInSeconds   Время в пределах последовательности, в которое выполняется прогнозирование преобразования.
@return Объект асинхронного прогноза, содержащий делегаты результата и ошибки.

Результат — `` UMovieSceneAsyncAction_SequencePrediction* ``.

Категория — Cinematics.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Player `` | `` UMovieSceneSequencePlayer* `` | — | — |
| `` TargetComponent `` | `` USceneComponent* `` | — | — |
| `` TimeInSeconds `` | `` float `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneAsyncAction_SequencePrediction:PredictWorldTransformAtTime ``

## `` MovieSceneAudioSection:GetAttenuationSettings ``

@return Возвращает настройки затухания

Результат — `` USoundAttenuation* ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneAudioSection:GetAttenuationSettings ``

## `` MovieSceneAudioSection:GetLooping ``

@return Возвращает разрешение зацикливания, если длительность секции больше длительности звука
Примечание: рекомендуется использовать IsRepeating(). Этот метод доступа станет устаревшим после удаления консольной переменной
Sequencer.Audio.UseRepeating, когда bRepeating останется единственным свойством.

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneAudioSection:GetLooping ``

## `` MovieSceneAudioSection:GetOverrideAttenuation ``

@return Возвращает статус использования настроек переопределения в этой секции

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneAudioSection:GetOverrideAttenuation ``

## `` MovieSceneAudioSection:GetPlayUntilFinished ``

Возвращает true, если секция должна воспроизводиться на протяжении всей длительности звука после её визуального окончания.

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneAudioSection:GetPlayUntilFinished ``

## `` MovieSceneAudioSection:GetPlaybackSound ``

Получает звук, который должен воспроизводиться в этом фрагменте с учётом требований локализации

Результат — `` USoundBase* ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneAudioSection:GetPlaybackSound ``

## `` MovieSceneAudioSection:GetSound ``

Получает звук для этой секции

Результат — `` USoundBase* ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneAudioSection:GetSound ``

## `` MovieSceneAudioSection:GetStartOffset ``

Получить смещение в начало аудиоролика

Результат — `` FFrameNumber ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneAudioSection:GetStartOffset ``

## `` MovieSceneAudioSection:GetSuppressSubtitles ``

@return Возвращает статус подавления субтитров

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneAudioSection:GetSuppressSubtitles ``

## `` MovieSceneAudioSection:IsPlayUntilFinishedEditable ``

Отражает Sequencer.Audio.UsePlayUntilFinished И то, что звук является однократным (а не разветвлённой схемой SoundCue).
Используется в качестве EditCondition для свойства UPROPERTY bPlayUntilFinished, чтобы флажок становился серым, если PUF нельзя применить.

Результат — `` bool ``.

Флаги — Final, Native, Private, Const.

`` /Script/MovieSceneTracks.MovieSceneAudioSection:IsPlayUntilFinishedEditable ``

## `` MovieSceneAudioSection:IsRepeatingCVarEnabled ``

Отражает Sequencer.Audio.UseRepeating для управления видимостью EditCondition свойств bLooping/bRepeating.

Результат — `` bool ``.

Флаги — Final, Native, Static, Private.

`` /Script/MovieSceneTracks.MovieSceneAudioSection:IsRepeatingCVarEnabled ``

## `` MovieSceneAudioSection:SetAttenuationSettings ``

Установить настройки затухания для этой аудиосекции

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAttenuationSettings `` | `` USoundAttenuation* `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneAudioSection:SetAttenuationSettings ``

## `` MovieSceneAudioSection:SetLooping ``

Зацикливать звук.
Примечание: рекомендуется использовать SetRepeating(). Станет устаревшим после удаления консольной переменной Sequencer.Audio.UseRepeating.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInLooping `` | `` bool `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneAudioSection:SetLooping ``

## `` MovieSceneAudioSection:SetOverrideAttenuation ``

Установить, следует ли переопределять затухание

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInOverrideAttenuation `` | `` bool `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneAudioSection:SetOverrideAttenuation ``

## `` MovieSceneAudioSection:SetPlayUntilFinished ``

Должна или нет секция воспроизводиться на протяжении всей длительности звука после её визуального окончания.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInPlayUntilFinished `` | `` bool `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneAudioSection:SetPlayUntilFinished ``

## `` MovieSceneAudioSection:SetRepeating ``

Повторять звук

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInRepeating `` | `` bool `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneAudioSection:SetRepeating ``

## `` MovieSceneAudioSection:SetSound ``

Задаёт звук этой секции

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSound `` | `` USoundBase* `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneAudioSection:SetSound ``

## `` MovieSceneAudioSection:SetStartOffset ``

Установить смещение в начало аудиоролика

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStartOffset `` | `` FFrameNumber `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneAudioSection:SetStartOffset ``

## `` MovieSceneAudioSection:SetSuppressSubtitles ``

Установить, следует ли подавлять субтитры

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInSuppressSubtitles `` | `` bool `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneAudioSection:SetSuppressSubtitles ``

## `` MovieSceneCVarSection:GetString ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — CVars.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneCVarSection:GetString ``

## `` MovieSceneCVarSection:SetFromString ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — CVars.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InString `` | `` FString `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneCVarSection:SetFromString ``

## `` MovieSceneCameraCutSection:GetCameraBindingID ``

Получает привязку камеры для этой секции CameraCut

Результат — `` FMovieSceneObjectBindingID ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneCameraCutSection:GetCameraBindingID ``

## `` MovieSceneCameraCutSection:SetCameraBindingID ``

Задаёт привязку камеры для этой секции CameraCut

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCameraBindingID `` | `` FMovieSceneObjectBindingID `` | out, reference, const | — |

`` /Script/MovieSceneTracks.MovieSceneCameraCutSection:SetCameraBindingID ``

## `` MovieSceneCinematicShotSection:GetShotDisplayName ``

@return Отображаемое название сцены. если пусто, возвращается название последовательности

Результат — `` FString ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneCinematicShotSection:GetShotDisplayName ``

## `` MovieSceneCinematicShotSection:SetShotDisplayName ``

Задать отображаемое название сцены

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InShotDisplayName `` | `` FString `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneCinematicShotSection:SetShotDisplayName ``

## `` MovieSceneComponentMaterialParameterSection:AddColorParameterKey ``

Добавляет ключ для отдельного параметра цвета в заданное время с заданным значением.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterInfo `` | `` FMaterialParameterInfo `` | out, reference, const | — |
| `` InTime `` | `` FFrameNumber `` | — | — |
| `` InValue `` | `` FLinearColor `` | — | — |
| `` InLayerName `` | `` FString `` | — | — |
| `` InAssetName `` | `` FString `` | — | — |
| `` InChannelNames `` | `` FParameterChannelNames `` | out, reference, const | `` () `` |
| `` DefaultInterpolation `` | `` EMovieSceneKeyInterpolation `` | — | `` Auto `` |

`` /Script/MovieSceneTracks.MovieSceneComponentMaterialParameterSection:AddColorParameterKey ``

## `` MovieSceneComponentMaterialParameterSection:AddScalarParameterKey ``

Добавляет ключ для отдельного скалярного параметра в заданное время с заданным значением.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterInfo `` | `` FMaterialParameterInfo `` | out, reference, const | — |
| `` InTime `` | `` FFrameNumber `` | — | — |
| `` InValue `` | `` float `` | — | — |
| `` InLayerName `` | `` FString `` | — | — |
| `` InAssetName `` | `` FString `` | — | — |
| `` DefaultInterpolation `` | `` EMovieSceneKeyInterpolation `` | — | `` Auto `` |

`` /Script/MovieSceneTracks.MovieSceneComponentMaterialParameterSection:AddScalarParameterKey ``

## `` MovieSceneComponentMaterialParameterSection:RemoveColorParameter ``

Удаляет параметр цвета из этой секции.

@param InParameterInfo Информация о параметре материала для параметра цвета, который необходимо удалить.
@returns Имеет значение true, если параметр с указанным названием был найден и удалён, в противном случае — false.

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterInfo `` | `` FMaterialParameterInfo `` | out, reference, const | — |

`` /Script/MovieSceneTracks.MovieSceneComponentMaterialParameterSection:RemoveColorParameter ``

## `` MovieSceneComponentMaterialParameterSection:RemoveScalarParameter ``

Удаляет скалярный параметр из этой секции.

@param InParameterInfo Информация о параметре материала для скалярного параметра, который необходимо удалить.
@returns Имеет значение true, если параметр с указанным названием был найден и удалён, в противном случае — false.

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterInfo `` | `` FMaterialParameterInfo `` | out, reference, const | — |

`` /Script/MovieSceneTracks.MovieSceneComponentMaterialParameterSection:RemoveScalarParameter ``

## `` MovieSceneDataLayerSection:GetDataLayerAssets ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<UDataLayerAsset*> ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneDataLayerSection:GetDataLayerAssets ``

## `` MovieSceneDataLayerSection:GetDesiredState ``

В метаданных движка назначение этой функции не описано.

Результат — `` EDataLayerRuntimeState ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneDataLayerSection:GetDesiredState ``

## `` MovieSceneDataLayerSection:GetFlushOnActivated ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneDataLayerSection:GetFlushOnActivated ``

## `` MovieSceneDataLayerSection:GetFlushOnUnload ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneDataLayerSection:GetFlushOnUnload ``

## `` MovieSceneDataLayerSection:GetPrerollState ``

В метаданных движка назначение этой функции не описано.

Результат — `` EDataLayerRuntimeState ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneDataLayerSection:GetPrerollState ``

## `` MovieSceneDataLayerSection:HasPreRoll ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Private, Const.

`` /Script/MovieSceneTracks.MovieSceneDataLayerSection:HasPreRoll ``

## `` MovieSceneDataLayerSection:SetDataLayerAssets ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDataLayerAssets `` | `` TArray<UDataLayerAsset*> `` | out, reference, const | — |

`` /Script/MovieSceneTracks.MovieSceneDataLayerSection:SetDataLayerAssets ``

## `` MovieSceneDataLayerSection:SetDesiredState ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDesiredState `` | `` EDataLayerRuntimeState `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneDataLayerSection:SetDesiredState ``

## `` MovieSceneDataLayerSection:SetFlushOnActivated ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bFlushOnActivated `` | `` bool `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneDataLayerSection:SetFlushOnActivated ``

## `` MovieSceneDataLayerSection:SetFlushOnUnload ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bFlushOnUnload `` | `` bool `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneDataLayerSection:SetFlushOnUnload ``

## `` MovieSceneDataLayerSection:SetPrerollState ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPrerollState `` | `` EDataLayerRuntimeState `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneDataLayerSection:SetPrerollState ``

## `` MovieSceneFadeTrackTestLibrary:GetManualFadeAmount ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Sequencer Tests.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayerCameraManager `` | `` APlayerCameraManager* `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneFadeTrackTestLibrary:GetManualFadeAmount ``

## `` MovieSceneLevelVisibilitySection:GetLevelNames ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FName> ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneLevelVisibilitySection:GetLevelNames ``

## `` MovieSceneLevelVisibilitySection:GetVisibility ``

В метаданных движка назначение этой функции не описано.

Результат — `` ELevelVisibility ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneLevelVisibilitySection:GetVisibility ``

## `` MovieSceneLevelVisibilitySection:SetLevelNames ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelNames `` | `` TArray<FName> `` | out, reference, const | — |

`` /Script/MovieSceneTracks.MovieSceneLevelVisibilitySection:SetLevelNames ``

## `` MovieSceneLevelVisibilitySection:SetVisibility ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InVisibility `` | `` ELevelVisibility `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneLevelVisibilitySection:SetVisibility ``

## `` MovieSceneParameterSection:AddBoolParameterKey ``

Добавляет ключ для отдельного логического параметра в заданное время с заданным значением.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | — | — |
| `` InTime `` | `` FFrameNumber `` | — | — |
| `` InValue `` | `` bool `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneParameterSection:AddBoolParameterKey ``

## `` MovieSceneParameterSection:AddColorParameterKey ``

Добавляет ключ для отдельного параметра цвета в заданное время с заданным значением.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | — | — |
| `` InTime `` | `` FFrameNumber `` | — | — |
| `` InValue `` | `` FLinearColor `` | — | — |
| `` DefaultInterpolation `` | `` EMovieSceneKeyInterpolation `` | — | `` Auto `` |

`` /Script/MovieSceneTracks.MovieSceneParameterSection:AddColorParameterKey ``

## `` MovieSceneParameterSection:AddScalarParameterKey ``

Добавляет ключ для отдельного скалярного параметра в заданное время с заданным значением.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | — | — |
| `` InTime `` | `` FFrameNumber `` | — | — |
| `` InValue `` | `` float `` | — | — |
| `` DefaultInterpolation `` | `` EMovieSceneKeyInterpolation `` | — | `` Auto `` |

`` /Script/MovieSceneTracks.MovieSceneParameterSection:AddScalarParameterKey ``

## `` MovieSceneParameterSection:AddTransformParameterKey ``

Добавляет ключ для отдельного параметра цвета в заданное время с заданным значением.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | — | — |
| `` InTime `` | `` FFrameNumber `` | — | — |
| `` InValue `` | `` FTransform `` | out, reference, const | — |
| `` DefaultInterpolation `` | `` EMovieSceneKeyInterpolation `` | — | `` Auto `` |

`` /Script/MovieSceneTracks.MovieSceneParameterSection:AddTransformParameterKey ``

## `` MovieSceneParameterSection:AddVector2DParameterKey ``

Добавляет ключ для отдельного параметра vector2D в заданное время с заданным значением.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | — | — |
| `` InTime `` | `` FFrameNumber `` | — | — |
| `` InValue `` | `` FVector2D `` | — | — |
| `` DefaultInterpolation `` | `` EMovieSceneKeyInterpolation `` | — | `` Auto `` |

`` /Script/MovieSceneTracks.MovieSceneParameterSection:AddVector2DParameterKey ``

## `` MovieSceneParameterSection:AddVectorParameterKey ``

Добавляет ключ для отдельного векторного параметра в заданное время с заданным значением.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | — | — |
| `` InTime `` | `` FFrameNumber `` | — | — |
| `` InValue `` | `` FVector `` | — | — |
| `` DefaultInterpolation `` | `` EMovieSceneKeyInterpolation `` | — | `` Auto `` |

`` /Script/MovieSceneTracks.MovieSceneParameterSection:AddVectorParameterKey ``

## `` MovieSceneParameterSection:GetParameterNames ``

Получает набор всех названий параметров, используемых в этой секции.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterNames `` | `` TSet<FName> `` | out | — |

`` /Script/MovieSceneTracks.MovieSceneParameterSection:GetParameterNames ``

## `` MovieSceneParameterSection:RemoveBoolParameter ``

Удаляет логический параметр из этой секции.

@param InParameterName Название логического параметра для удаления.
@returns True, если параметр с указанным названием был найден и удалён, в противном случае false.

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneParameterSection:RemoveBoolParameter ``

## `` MovieSceneParameterSection:RemoveColorParameter ``

Удаляет параметр цвета из этой секции.

@param InParameterName Название параметра цвета для удаления.
@returns True, если параметр с указанным названием был найден и удалён, в противном случае false.

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneParameterSection:RemoveColorParameter ``

## `` MovieSceneParameterSection:RemoveScalarParameter ``

Удаляет скалярный параметр из этой секции.

@param InParameterName Название скалярного параметра для удаления.
@returns True, если параметр с указанным названием был найден и удалён, в противном случае false.

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneParameterSection:RemoveScalarParameter ``

## `` MovieSceneParameterSection:RemoveTransformParameter ``

Удаляет параметр преобразования из этой секции.

@param InParameterName Название параметра преобразования для удаления.
@returns True, если параметр с указанным названием был найден и удалён, в противном случае false.

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneParameterSection:RemoveTransformParameter ``

## `` MovieSceneParameterSection:RemoveVector2DParameter ``

Удаляет параметр vector2D из этой секции.

@param InParameterName Название параметра vector2D для удаления.
@returns True, если параметр с указанным названием был найден и удалён, в противном случае false.

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneParameterSection:RemoveVector2DParameter ``

## `` MovieSceneParameterSection:RemoveVectorParameter ``

Удаляет векторный параметр из этой секции.

@param InParameterName Название векторного параметра для удаления.
@returns True, если параметр с указанным названием был найден и удалён, в противном случае false.

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FName `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneParameterSection:RemoveVectorParameter ``

## `` MovieSceneReplaceableActorBinding_BPBase:BP_InitReplaceableBinding ``

Вызывается после создания привязки, чтобы разрешить заменяемому элементу инициализировать любые составляющие данных из исходного объекта.

Результат — `` void ``.

Флаги — Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceObject `` | `` UObject* `` | — | — |
| `` OwnerMovieScene `` | `` UMovieScene* `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneReplaceableActorBinding_BPBase:BP_InitReplaceableBinding ``

## `` MovieSceneReplaceableActorBinding_BPBase:BP_ResolveRuntimeBinding ``

Нужно реализовать. Вызывается за пределами редактора / в среде выполнения для динамического перерасчёта привязки. При этом в мирах/Sequencer редактора будет использовать привязку PreviewSpawnable для создания объекта предпросмотра.
Если объект не будет возвращён, BindingOverrides в Sequencer всё равно можно будет использовать для динамической привязки объекта.

Результат — `` FMovieSceneBindingResolveResult ``.

Флаги — Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ResolveContext `` | `` FMovieSceneBindingResolveContext `` | out, reference, const | — |

`` /Script/MovieSceneTracks.MovieSceneReplaceableActorBinding_BPBase:BP_ResolveRuntimeBinding ``

## `` MovieSceneReplaceableActorBinding_BPBase:BP_SupportsBindingCreationFromObject ``

Вызывается в привязке для определения того, поддерживает этот тип привязки создание привязки из переданного объекта или нет.

Результат — `` bool ``.

Флаги — Native, Event, Public, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceObject `` | `` UObject* `` | const | — |

`` /Script/MovieSceneTracks.MovieSceneReplaceableActorBinding_BPBase:BP_SupportsBindingCreationFromObject ``

## `` MovieSceneSkeletalAnimationTrack:GetSwapRootBone ``

В метаданных движка назначение этой функции не описано.

Результат — `` ESwapRootBone ``.

Флаги — Final, RequiredAPI, Native, Public, Const.

`` /Script/MovieSceneTracks.MovieSceneSkeletalAnimationTrack:GetSwapRootBone ``

## `` MovieSceneSkeletalAnimationTrack:SetSwapRootBone ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` ESwapRootBone `` | — | — |

`` /Script/MovieSceneTracks.MovieSceneSkeletalAnimationTrack:SetSwapRootBone ``

## `` MovieSceneTransformOrigin:BP_GetTransformOrigin ``

Получение преобразования, относительно которого должны определяться все секции абсолютного преобразования компонента. Масштаб игнорируется.

Результат — `` FTransform ``.

Категория — Sequencer|Section.

Флаги — RequiredAPI, Event, Protected, HasDefaults, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

`` /Script/MovieSceneTracks.MovieSceneTransformOrigin:BP_GetTransformOrigin ``

