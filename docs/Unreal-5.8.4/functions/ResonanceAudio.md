# ResonanceAudio

[Все модули](README.md)

## `` ResonanceAudioBlueprintFunctionLibrary:GetGlobalReverbPreset ``

Эта функция получает заготовку глобальной реверберации для резонанса звука

Результат — `` UResonanceAudioReverbPluginPreset* ``.

Категория — ResonanceAudio|GlobalReverbPreset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/ResonanceAudio.ResonanceAudioBlueprintFunctionLibrary:GetGlobalReverbPreset ``

## `` ResonanceAudioBlueprintFunctionLibrary:SetGlobalReverbPreset ``

Эта функция переопределяет заготовку глобальной реверберации для резонанса звука

Результат — `` void ``.

Категория — ResonanceAudio|GlobalReverbPreset.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPreset `` | `` UResonanceAudioReverbPluginPreset* `` | — | — |

`` /Script/ResonanceAudio.ResonanceAudioBlueprintFunctionLibrary:SetGlobalReverbPreset ``

## `` ResonanceAudioReverbPluginPreset:SetEnableRoomEffects ``

Включает/отключает эффекты резонанса звука в помещении

Результат — `` void ``.

Категория — Resonance Audio Room Effect Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInEnableRoomEffects `` | `` bool `` | — | — |

`` /Script/ResonanceAudio.ResonanceAudioReverbPluginPreset:SetEnableRoomEffects ``

## `` ResonanceAudioReverbPluginPreset:SetReflectionScalar ``

Устанавливает коэффициент усиления ранних отражений

Результат — `` void ``.

Категория — Resonance Audio Room Effect Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InReflectionScalar `` | `` float `` | — | — |

`` /Script/ResonanceAudio.ResonanceAudioReverbPluginPreset:SetReflectionScalar ``

## `` ResonanceAudioReverbPluginPreset:SetReverbBrightness ``

Повышает количество раз высокочастотной реверберации при положительном значении и уменьшает — при отрицательном.
Не производит эффекта, если установлено значение 0,0

Результат — `` void ``.

Категория — Resonance Audio Room Effect Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InReverbBrightness `` | `` float `` | — | — |

`` /Script/ResonanceAudio.ResonanceAudioReverbPluginPreset:SetReverbBrightness ``

## `` ResonanceAudioReverbPluginPreset:SetReverbGain ``

Устанавливает множитель усиления реверберации

Результат — `` void ``.

Категория — Resonance Audio Room Effect Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InReverbGain `` | `` float `` | — | — |

`` /Script/ResonanceAudio.ResonanceAudioReverbPluginPreset:SetReverbGain ``

## `` ResonanceAudioReverbPluginPreset:SetReverbTimeModifier ``

Регулирует время реверберации во всех диапазонах частот за счёт умножения рассчитанных значений на этот коэффициент.
Не производит эффекта, если установлено значение 1,0

Результат — `` void ``.

Категория — Resonance Audio Room Effect Settings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InReverbTimeModifier `` | `` float `` | — | — |

`` /Script/ResonanceAudio.ResonanceAudioReverbPluginPreset:SetReverbTimeModifier ``

## `` ResonanceAudioReverbPluginPreset:SetRoomDimensions ``

Устанавливает размеры помещения в 3D-пространстве

Результат — `` void ``.

Категория — Resonance Audio Room Effect Settings.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDimensions `` | `` FVector `` | out, reference, const | — |

`` /Script/ResonanceAudio.ResonanceAudioReverbPluginPreset:SetRoomDimensions ``

## `` ResonanceAudioReverbPluginPreset:SetRoomMaterials ``

Устанавливает акустические материалы резонанса звука в помещении

Результат — `` void ``.

Категория — Resonance Audio Room Effect Settings.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMaterials `` | `` TArray<ERaMaterialName> `` | out, reference, const | — |

`` /Script/ResonanceAudio.ResonanceAudioReverbPluginPreset:SetRoomMaterials ``

## `` ResonanceAudioReverbPluginPreset:SetRoomPosition ``

Устанавливает положение помещения в 3D-пространстве

Результат — `` void ``.

Категория — Resonance Audio Room Effect Settings.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPosition `` | `` FVector `` | out, reference, const | — |

`` /Script/ResonanceAudio.ResonanceAudioReverbPluginPreset:SetRoomPosition ``

## `` ResonanceAudioReverbPluginPreset:SetRoomRotation ``

Устанавливает поворот помещения в 3D-пространстве

Результат — `` void ``.

Категория — Resonance Audio Room Effect Settings.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRotation `` | `` FQuat `` | out, reference, const | — |

`` /Script/ResonanceAudio.ResonanceAudioReverbPluginPreset:SetRoomRotation ``

## `` ResonanceAudioSpatializationSourceSettings:SetSoundSourceDirectivity ``

Устанавливает направленность источника звука, применяет и обновляет его

Результат — `` void ``.

Категория — ResonanceAudio|SoundSourceSpatializationSettings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPattern `` | `` float `` | — | — |
| `` InSharpness `` | `` float `` | — | — |

`` /Script/ResonanceAudio.ResonanceAudioSpatializationSourceSettings:SetSoundSourceDirectivity ``

## `` ResonanceAudioSpatializationSourceSettings:SetSoundSourceSpread ``

Устанавливает ширину источника звука, применяет и обновляет его

Результат — `` void ``.

Категория — ResonanceAudio|SoundSourceSpatializationSettings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSpread `` | `` float `` | — | — |

`` /Script/ResonanceAudio.ResonanceAudioSpatializationSourceSettings:SetSoundSourceSpread ``

