# AnimationModifierLibrary

[Все модули](README.md)

## `` MotionExtractorUtilityLibrary:GenerateCurveName ``

Генерирует название кривой на основе входных настроек.

@param BoneName                          Название кости
@param MotionType            Какой тип движения представляет данная кривая (перенос, вращение, скорость и т. д.)
@param Axis                              По какой оси (осям) было извлечено движение для этой кривой

Результат — `` FName ``.

Категория — Motion Extractor Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneName `` | `` FName `` | — | — |
| `` MotionType `` | `` EMotionExtractor_MotionType `` | — | — |
| `` Axis `` | `` EMotionExtractor_Axis `` | — | — |

`` /Script/AnimationModifierLibrary.MotionExtractorUtilityLibrary:GenerateCurveName ``

## `` MotionExtractorUtilityLibrary:GetDesiredValue ``

Возвращает требуемое значение из извлечённых поз на основе входных настроек.

@param BoneTransform         Преобразование кости текущего кадра
@param LastBoneTransform     Преобразование кости последнего кадра. Не используется, если скорости не рассчитываются.
@param DeltaTime                         Шаг времени, используемый между текущим и последним преобразованиями кости. Не используется, если скорости не рассчитываются.
@param MotionType            Какой тип движения необходимо извлечь (перенос, вращение, скорость и т. д.)
@param Axis                              По какой оси/осям извлекать движение

Результат — `` float ``.

Категория — Motion Extractor Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneTransform `` | `` FTransform `` | out, reference, const | — |
| `` LastBoneTransform `` | `` FTransform `` | out, reference, const | — |
| `` DeltaTime `` | `` float `` | — | — |
| `` MotionType `` | `` EMotionExtractor_MotionType `` | — | — |
| `` Axis `` | `` EMotionExtractor_Axis `` | — | — |

`` /Script/AnimationModifierLibrary.MotionExtractorUtilityLibrary:GetDesiredValue ``

## `` MotionExtractorUtilityLibrary:GetMovingRangesFromRootMotion ``

Возвращает диапазоны (от X/начало до Y/конец) в указанной последовательности анимации, в которых анимация считается движущейся.

@param AnimSequence                   Последовательность анимации для проверки
@param StopSpeedThreshold             Скорость корневого движения, при которой анимация считается движущейся.
@param SampleRate                             Частота дискретизации анимации. Рекомендуется использовать большие значения, если анимация включает очень резкие изменения направления.

Результат — `` TArray<FVector2D> ``.

Категория — Motion Extractor Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimSequence `` | `` UAnimSequence* `` | const | — |
| `` StopSpeedThreshold `` | `` float `` | — | `` 10.000000 `` |
| `` SampleRate `` | `` float `` | — | `` 120.000000 `` |

`` /Script/AnimationModifierLibrary.MotionExtractorUtilityLibrary:GetMovingRangesFromRootMotion ``

## `` MotionExtractorUtilityLibrary:GetStoppedRangesFromRootMotion ``

Возвращает диапазоны (от X/начало до Y/конец) в указанной последовательности анимации, в которых анимация считается остановившейся.

@param AnimSequence                   Последовательность анимации для проверки
@param StopSpeedThreshold             Скорость корневого движения, меньше которой анимация считается остановившейся.
@param SampleRate                             Частота дискретизации анимации. Рекомендуется использовать большие значения, если анимация включает очень резкие изменения направления.

Результат — `` TArray<FVector2D> ``.

Категория — Motion Extractor Utility.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AnimSequence `` | `` UAnimSequence* `` | const | — |
| `` StopSpeedThreshold `` | `` float `` | — | `` 10.000000 `` |
| `` SampleRate `` | `` float `` | — | `` 120.000000 `` |

`` /Script/AnimationModifierLibrary.MotionExtractorUtilityLibrary:GetStoppedRangesFromRootMotion ``

