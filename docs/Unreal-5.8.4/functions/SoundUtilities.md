# SoundUtilities

[Все модули](README.md)

## `` SoundUtilitiesBPFunctionLibrary:ConvertDecibelsToLinear ``

Преобразует шкалу в децибелах в линейную шкалу
@param InDecibels    Значение в децибелах, которое преобразуется в скалярное значение линейного усиления
@return                              Результирующее линейное усиление

`` /Script/SoundUtilities.SoundUtilitiesBPFunctionLibrary:ConvertDecibelsToLinear ``

## `` SoundUtilitiesBPFunctionLibrary:ConvertLinearToDecibels ``

Преобразует громкость линейной шкалы в децибелы
@param InLinear                                      Значение линейной шкалы для преобразования в децибелы
@param InFloor                                       Значение пола для сверки
@return                                                      Возвращает значение введённой линейной шкалы в децибелах

`` /Script/SoundUtilities.SoundUtilitiesBPFunctionLibrary:ConvertLinearToDecibels ``

## `` SoundUtilitiesBPFunctionLibrary:GetBandwidthFromQ ``

Вспомогательная функция для получения полосы пропускания из значения Q
@param InQ   Значение Q для преобразования в полосу пропускания
@return              Значение полосы пропускания, которое соответствует заданному значению Q

`` /Script/SoundUtilities.SoundUtilitiesBPFunctionLibrary:GetBandwidthFromQ ``

## `` SoundUtilitiesBPFunctionLibrary:GetBeatTempo ``

Рассчитывает время такта в секундах на основе указанных значений УВМ, множителя такта и делений целой ноты.

`` /Script/SoundUtilities.SoundUtilitiesBPFunctionLibrary:GetBeatTempo ``

## `` SoundUtilitiesBPFunctionLibrary:GetFrequencyFromMIDIPitch ``

Вычисляет значения частоты на основе ввода наклона MIDI
@param MidiNote      Примечание MIDI для вычисления частоты
@return                      Возвращает частоту в Гц, соответствующую вводу MIDI

`` /Script/SoundUtilities.SoundUtilitiesBPFunctionLibrary:GetFrequencyFromMIDIPitch ``

## `` SoundUtilitiesBPFunctionLibrary:GetFrequencyMultiplierFromSemitones ``

Возвращает множитель частоты для масштабирования базовой частоты с учётом входных полутонов
@param InPitchSemitones       Количество полутонов, на которое можно изменить частоту
@return                                       Множитель частоты, соответствующий заданному изменению в полутонах

`` /Script/SoundUtilities.SoundUtilitiesBPFunctionLibrary:GetFrequencyMultiplierFromSemitones ``

## `` SoundUtilitiesBPFunctionLibrary:GetGainFromMidiVelocity ``

При значении скорости [0, 127] вернуть линейный коэффициент усиления
@param InVelocity    Значение скорости MIDI для расчёта усиления
@return                              Усиление, соответствующее значению MIDI

`` /Script/SoundUtilities.SoundUtilitiesBPFunctionLibrary:GetGainFromMidiVelocity ``

## `` SoundUtilitiesBPFunctionLibrary:GetLinearFrequencyClamped ``

Возвращает линейную частоту входного значения. Сопоставляет значения области и диапазона логарифмической функции с линейными выходными значениями (подходит для представления линейного
ползунка / визуализации логарифмической частоты). Противоположность функции GetLogFrequencyClamped.
@param InValue                                       Логарифмическое значение, преобразуемое в линейную частоту
@param InDomain                                      Область, которая используется при преобразовании линейной шкалы в логарифмическую и наоборот
@param InRange                                       Диапазон, используемый при преобразовании линейной шкалы в логарифмическую и наоборот
@return                                                      Линейная частота заданного логарифмического ввода

`` /Script/SoundUtilities.SoundUtilitiesBPFunctionLibrary:GetLinearFrequencyClamped ``

## `` SoundUtilitiesBPFunctionLibrary:GetLogFrequencyClamped ``

Возвращает логарифмическую частоту входного значения. Распределяет значения линейного домена и диапазона в выходные логарифмические значения (рекомендуется для линейного ползунка регулировки частоты)
@param InValue                                       Линейное значение, конвертируемое в логарифмическую частоту
@param InDomain                                      Домен, который используется при конвертации линейной шкалы в логарифмическую и наоборот
@param InRange                                       Диапазон, используемый при конвертации линейной шкалы в логарифмическую и наоборот
@return                                                      Возвращает логарифмическую частоту данного ввода

`` /Script/SoundUtilities.SoundUtilitiesBPFunctionLibrary:GetLogFrequencyClamped ``

## `` SoundUtilitiesBPFunctionLibrary:GetMIDIPitchFromFrequency ``

Вычисляет значения высоты тона MIDI на основе входной частоты
@param Frequency             Частота в Гц, которую нужно преобразовать в MIDI
@return                              Возвращает ноту MIDI, ближайшую к введённой частоте

`` /Script/SoundUtilities.SoundUtilitiesBPFunctionLibrary:GetMIDIPitchFromFrequency ``

## `` SoundUtilitiesBPFunctionLibrary:GetPitchScaleFromMIDIPitch ``

Вычисляет скаляр высоты тона на основе начальной частоты и желаемой выходной высоты тона MIDI
@param BaseMidiNote          Нота MIDI, соответствующая начальной частоте
@param TargetMidiNote        Нота MIDI, соответствующая желаемой конечной частоте
@return                                      Коэффициент изменения высоты тона базовой ноты,
                                                     чтобы она соответствовала высоте тона целевой ноты MIDI

`` /Script/SoundUtilities.SoundUtilitiesBPFunctionLibrary:GetPitchScaleFromMIDIPitch ``

## `` SoundUtilitiesBPFunctionLibrary:GetQFromBandwidth ``

Вспомогательная функция для получения значения Q из ширины полосы пропускания
@param InBandwidth   Значение ширины полосы пропускания для преобразования в Q
@return                              Соответствующее значение Q для данной ширины полосы пропускания

`` /Script/SoundUtilities.SoundUtilitiesBPFunctionLibrary:GetQFromBandwidth ``

