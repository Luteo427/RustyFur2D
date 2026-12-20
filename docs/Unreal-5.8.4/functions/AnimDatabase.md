# AnimDatabase

[Все модули](README.md)

## `` AnimDatabase:FindBoneIndex ``

Находит индекс кости для заданного имени кости в скелете базы данных

`` /Script/AnimDatabase.AnimDatabase:FindBoneIndex ``

## `` AnimDatabase:FindBoneIndices ``

Находит индексы костей, соответствующие заданным именам костей в скелете базы данных

`` /Script/AnimDatabase.AnimDatabase:FindBoneIndices ``

## `` AnimDatabase:FindSequenceIndex ``

Находит индекс последовательности, связанный с данной анимацией

`` /Script/AnimDatabase.AnimDatabase:FindSequenceIndex ``

## `` AnimDatabase:GetAnimSequence ``

Получает указатель на анимацию, соответствующую определённому индексу последовательности

`` /Script/AnimDatabase.AnimDatabase:GetAnimSequence ``

## `` AnimDatabase:GetBoneName ``

Получает имя кости для заданного индекса кости в скелете базы данных

`` /Script/AnimDatabase.AnimDatabase:GetBoneName ``

## `` AnimDatabase:GetBoneNames ``

Получает имена всех костей скелета

`` /Script/AnimDatabase.AnimDatabase:GetBoneNames ``

## `` AnimDatabase:GetBoneNum ``

Получает количество костей в скелете базы данных

`` /Script/AnimDatabase.AnimDatabase:GetBoneNum ``

## `` AnimDatabase:GetBoneParent ``

Получает индекс родительской кости

`` /Script/AnimDatabase.AnimDatabase:GetBoneParent ``

## `` AnimDatabase:GetBoneParents ``

Получает массив индексов родительских костей для скелета базы данных

`` /Script/AnimDatabase.AnimDatabase:GetBoneParents ``

## `` AnimDatabase:GetBoneReferenceLocation ``

Получает положение кости в эталонном скелете

`` /Script/AnimDatabase.AnimDatabase:GetBoneReferenceLocation ``

## `` AnimDatabase:GetBoneReferenceLocations ``

Получает положения костей в эталонном скелете

`` /Script/AnimDatabase.AnimDatabase:GetBoneReferenceLocations ``

## `` AnimDatabase:GetBoneReferenceRotation ``

Получает вращение кости в эталонном скелете

`` /Script/AnimDatabase.AnimDatabase:GetBoneReferenceRotation ``

## `` AnimDatabase:GetBoneReferenceRotations ``

Получает вращения костей в эталонном скелете

`` /Script/AnimDatabase.AnimDatabase:GetBoneReferenceRotations ``

## `` AnimDatabase:GetBoneReferenceScale ``

Получает масштаб кости в эталонном скелете

`` /Script/AnimDatabase.AnimDatabase:GetBoneReferenceScale ``

## `` AnimDatabase:GetClosestFrameFromSequenceTime ``

Получает ближайший кадр, связанный со временем последовательности

`` /Script/AnimDatabase.AnimDatabase:GetClosestFrameFromSequenceTime ``

## `` AnimDatabase:GetContentHash ``

Получает значение хэша, которое можно использовать для проверки изменения базового содержимого в базе данных или свойств базы данных. На этот хэш не следует полагаться для
надёжного обнаружения изменений, поэтому его следует использовать только в некритических целях (например, обновления интерфейса).

`` /Script/AnimDatabase.AnimDatabase:GetContentHash ``

## `` AnimDatabase:GetFrameRate ``

Получить частоту кадров базы данных

`` /Script/AnimDatabase.AnimDatabase:GetFrameRate ``

## `` AnimDatabase:GetIsMirrored ``

Возвращает, соответствует ли данный индекс последовательности зеркальной анимации.

`` /Script/AnimDatabase.AnimDatabase:GetIsMirrored ``

## `` AnimDatabase:GetMirrorDataTable ``

Получить указатель на таблицу отражения базы данных

`` /Script/AnimDatabase.AnimDatabase:GetMirrorDataTable ``

## `` AnimDatabase:GetSequenceAssetName ``

Получает название ресурса для индекса последовательности

`` /Script/AnimDatabase.AnimDatabase:GetSequenceAssetName ``

## `` AnimDatabase:GetSequenceDuration ``

Возвращает длительность последовательности в секундах

`` /Script/AnimDatabase.AnimDatabase:GetSequenceDuration ``

## `` AnimDatabase:GetSequenceFrameNum ``

Получает количество кадров в последовательности

`` /Script/AnimDatabase.AnimDatabase:GetSequenceFrameNum ``

## `` AnimDatabase:GetSequenceNum ``

Получает количество последовательностей в базе данных. Это будет в два раза больше количества записей, если предоставлена таблица отражения.

`` /Script/AnimDatabase.AnimDatabase:GetSequenceNum ``

## `` AnimDatabase:GetSequencePathString ``

Получает строку пути для индекса последовательности

`` /Script/AnimDatabase.AnimDatabase:GetSequencePathString ``

## `` AnimDatabase:GetSequenceTimeFromFrame ``

Получает время последовательности для начала заданного кадра

`` /Script/AnimDatabase.AnimDatabase:GetSequenceTimeFromFrame ``

## `` AnimDatabase:GetSkeleton ``

Получить указатель на скелет базы данных

`` /Script/AnimDatabase.AnimDatabase:GetSkeleton ``

## `` AnimDatabase:GetTotalDuration ``

Получает общую длительность всех последовательностей

`` /Script/AnimDatabase.AnimDatabase:GetTotalDuration ``

## `` AnimDatabase:GetTotalFrameNum ``

Получает общее количество кадров во всех последовательностях

`` /Script/AnimDatabase.AnimDatabase:GetTotalFrameNum ``

## `` AnimDatabase:WaitForCompressionOnAnimSequence ``

Ожидает завершения сжатия анимации для заданных последовательности. Обычно лучше делать это перед попыткой получить образцы последовательности,
в противном случае процесс расчёта может занять слишком длительное время.

`` /Script/AnimDatabase.AnimDatabase:WaitForCompressionOnAnimSequence ``

## `` AnimDatabase:WaitForCompressionOnAnimSequences ``

Ожидает завершения сжатия анимации для заданных последовательностей. Обычно лучше делать это перед попыткой получить образцы последовательности,
в противном случае процесс расчёта может занять слишком длительное время.

`` /Script/AnimDatabase.AnimDatabase:WaitForCompressionOnAnimSequences ``

## `` AnimDatabaseDebugDraw:DrawDebug ``

Функция отладочной отрисовки, которая вызывается каждый кадр с текущим состоянием позы, базой данных и информацией об атрибутах

`` /Script/AnimDatabase.AnimDatabaseDebugDraw:DrawDebug ``

## `` AnimDatabaseDebugDraw:InitializeDrawDebug ``

Создать необходимые атрибуты кадра или другие данные. Эта функция вызывается один раз при инициализации класса

`` /Script/AnimDatabase.AnimDatabaseDebugDraw:InitializeDrawDebug ``

## `` AnimDatabaseFrameAttributeFunction:MakeFrameAttribute ``

Обратный вызов, создающий FrameAttribute из UAnimDatabase

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeFunction:MakeFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:AttributeTypeName ``

Получает название для заданного типа

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:AttributeTypeName ``

## `` AnimDatabaseFrameAttributeLibrary:AttributeTypeSize ``

Получает размер (количество каналов в FrameAttribute) для заданного типа

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:AttributeTypeSize ``

## `` AnimDatabaseFrameAttributeLibrary:FindFrameAttributeMaximum ``

Находит последовательность и кадр последовательности с наибольшим значением атрибута кадра с плавающей запятой

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FindFrameAttributeMaximum ``

## `` AnimDatabaseFrameAttributeLibrary:FindFrameAttributeMinimum ``

Находит последовательность и кадр последовательности с наименьшим значением атрибута кадра с плавающей запятой

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FindFrameAttributeMinimum ``

## `` AnimDatabaseFrameAttributeLibrary:FindFrameAttributeMinimumSequence ``

Находит последовательность с наименьшим значением атрибута кадра с плавающей запятой

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FindFrameAttributeMinimumSequence ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAbs ``

Принимает абсолютное значение атрибута кадра. Предполагается, что операция допустима для типа ввода

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAbs ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAdd ``

Добавляет два атрибута кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAdd ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAddAngleDegrees ``

Добавляет постоянное значение угла в градусах к атрибуту кадра угла.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAddAngleDegrees ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAddAngleRadians ``

Добавляет постоянное значение угла в радианах к атрибуту кадра угла.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAddAngleRadians ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAddFloat ``

Добавляет постоянное значение с плавающей запятой к атрибуту кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAddFloat ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAddVector ``

Добавляет постоянное значение вектора к атрибуту кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAddVector ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAnd ``

Вычисляет логическое И для двух логических атрибутов кадра

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAnd ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAngleAtFrameDegrees ``

Выбрать указанный FrameAttribute в указанных последовательности и кадре в качестве угла в градусах. Возвращает false, если последовательность и кадр не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAngleAtFrameDegrees ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAngleAtFrameRadians ``

Получить образец заданного FrameAttribute в указанной последовательности и кадре как угол в радианах. Возвращает false, если последовательность и кадр не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAngleAtFrameRadians ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAngleAverageDegrees ``

Вычисляет среднее значение атрибута кадра угла в градусах

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAngleAverageDegrees ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAngleAverageRadians ``

Вычисляет среднее значение атрибута кадра угла в радианах

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAngleAverageRadians ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAngleMinAndMaxDegrees ``

Вычисляет минимум и максимум атрибута кадра угла в градусах

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAngleMinAndMaxDegrees ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAngleMinAndMaxRadians ``

Вычисляет минимальное и максимальное значения атрибута кадра угла в радианах

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAngleMinAndMaxRadians ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAngleToFloatDegrees ``

Преобразует атрибут кадра угла в атрибут кадра с плавающей запятой в градусах

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAngleToFloatDegrees ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAngleToFloatRadians ``

Преобразует атрибут кадра угла в атрибут кадра с плавающей запятой в радианах

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAngleToFloatRadians ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAngularVelocityAtFrame ``

Получить образец заданного FrameAttribute в заданной последовательности и кадре как угловую скорость. Возвращает false, если последовательность и кадр не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAngularVelocityAtFrame ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAnimSequences ``

Получает диапазоны кадров, связанные с заданным атрибутом кадра

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAnimSequences ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeApplyTransformDirection ``

Применяет преобразование к постоянному вектору направления. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeApplyTransformDirection ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeApplyTransformLocation ``

Применяет преобразование к постоянному вектору местоположения. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeApplyTransformLocation ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAtan2 ``

Вычисляет значение atan2 двух атрибутов кадра. Предполагается, что вводы являются атрибутами с плавающей запятой. Вывод — это атрибут угла.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAtan2 ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeAverageStd ``

Вычисляет среднее стандартное отклонение по всем каналам атрибута кадра

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeAverageStd ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeBoneSpeed ``

Вычисляет атрибут с плавающей запятой, представляющий глобальную скорость заданного сустава.

@param Database База данных для использования
@param FrameRanges Диапазоны в базе данных для использования
@param BoneName Имя кости, для которой вычисляется скорость

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeBoneSpeed ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeBoolAtFrame ``

Получить значение заданного FrameAttribute в указанной последовательности и кадре как логическое значение. Возвращает false, если последовательность и кадр не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeBoolAtFrame ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeBoolToFloat ``

Преобразует атрибут кадра типа bool в атрибут кадра типа float

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeBoolToFloat ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeBoolToFrameRanges ``

Преобразует атрибут кадра типа bool в диапазоны кадров

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeBoolToFrameRanges ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeContactCurve ``

Вычисляет атрибут типа float, представляющий состояние контакта для указанного шарнира.

@param Database                                                      База данных для использования
@param FrameRanges                                           Диапазоны в базе данных для использования
@param BoneName                                                      Название кости, для которой вычисляется состояние контакта
@param HeightThreshold                                       Максимальная высота (в см), при которой кость может считаться находящейся в контакте
@param VelocityThreshold                                     Максимальная скорость (в см/с), при которой кость может считаться находящейся в контакте
@param bFilterCurve                                          Применять ли к кривой фильтр голосования большинства
@param MajorityVoteFilterWidth                       Ширина фильтра (в кадрах) для фильтра голосования большинства, используемого для удаления очень коротких переходов контакта.
                                                                                     Периоды контакта (или отсутствия контакта) длительностью менее половины этого значения будут удалены.
@param bSmoothCurve                                          Применять ли фильтр сглаживания к кривой
@param SmoothingAmount                                       Величина сглаживания, применяемая к результирующей кривой контакта (в кадрах)

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeContactCurve ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeContactFrames ``

Вычисляет объект кадров, представляющий моменты начала контакта для заданного сустава.

@param Database                                                      База данных для использования
@param FrameRanges                                           Диапазоны в базе данных для использования
@param BoneName                                                      Название кости, для которой вычисляется состояние контакта
@param HeightThreshold                                       Максимальная высота (в см), при которой кость может считаться находящейся в контакте
@param VelocityThreshold                                     Максимальная скорость (в см/с), при которой кость может считаться находящейся в контакте
@param bFilterCurve                                          Применять ли к кривой фильтр голосования большинства
@param MajorityVoteFilterWidth                       Ширина фильтра (в кадрах) для фильтра голосования большинства, используемого для удаления очень коротких переходов контакта.
                                                                                     Периоды контакта (или отсутствия контакта) длительностью менее половины этого значения будут удалены.
@param FrameOffset Количество времени до контакта (в секундах), при котором берётся кадр
@param bIgnoreFirstFrame Удаляет кадры контакта, возникающие на первом кадре диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeContactFrames ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeContactRanges ``

Вычисляет объект диапазона кадров, представляющий моменты начала контакта для заданного сустава.

@param Database                                                      База данных для использования
@param FrameRanges                                           Диапазоны в базе данных для использования
@param BoneName                                                      Название кости, для которой вычисляется состояние контакта
@param HeightThreshold                                       Максимальная высота (в см), при которой кость может считаться находящейся в контакте
@param VelocityThreshold                                     Максимальная скорость (в см/с), при которой кость может считаться находящейся в контакте
@param bFilterCurve                                          Применять ли к кривой фильтр голосования большинства
@param MajorityVoteFilterWidth                       Ширина фильтра (в кадрах) для фильтра голосования большинства, используемого для удаления очень коротких переходов контакта.
                                                                                     периоды контакта (или отсутствия контакта) длительностью менее половины этого значения будут удалены.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeContactRanges ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeCopy ``

Копирует атрибут кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeCopy ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeCos ``

Вычисляет значение cos атрибута кадра. Предполагается, что ввод — это атрибут угла.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeCos ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeCross ``

Вычисляет перекрёстное произведение двух атрибутов кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeCross ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeDirectionAtFrame ``

Получить образец заданного FrameAttribute в указанной последовательности и кадре как направление. Возвращает false, если последовательность и кадр не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeDirectionAtFrame ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeDirectionAverage ``

Вычисляет среднее значение атрибута кадра направления

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeDirectionAverage ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeDirectionMatchingDistance ``

Вычисляет атрибут кадра с плавающей запятой, представляющий расстояние совпадения между неким атрибутом кадра направления и постоянным значением направления.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeDirectionMatchingDistance ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeDirectionToLocation ``

Преобразует атрибут кадра направления в атрибут кадра местоположения

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeDirectionToLocation ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeDirectionsAtFrame ``

Получить выборку заданных FrameAttributes в указанной последовательности и кадре в виде массива направлений. Возвращает false, если последовательность и кадр не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeDirectionsAtFrame ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeDivide ``

Делит два атрибута кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeDivide ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeDivideFloat ``

Делит атрибут кадра на постоянное значение с плавающей запятой. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeDivideFloat ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeDivideQuat ``

Делит атрибут кадра на постоянное значение кватерниона. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeDivideQuat ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeDivideTransform ``

Делит атрибут кадра на постоянное значение преобразования. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeDivideTransform ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeDivideVector ``

Делит атрибут кадра на постоянное значение вектора. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeDivideVector ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeDot ``

Вычисляет скалярное произведение двух атрибутов кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeDot ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeDynamicWeightedSum ``

Вычисляет взвешенную сумму нескольких атрибутов кадра, где веса являются динамическими. Предполагается, что все имеют одинаковый тип

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeDynamicWeightedSum ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeEqual ``

Возвращает атрибут кадра типа bool, описывающий, равны ли два атрибута кадра численно на каждом кадре

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeEqual ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeEqualTransform ``

Возвращает атрибут кадра типа bool, описывающий, равен ли заданный атрибут преобразования предоставленному преобразованию на каждом кадре

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeEqualTransform ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeEventAtFrame ``

Получить значение заданного FrameAttribute в указанной последовательности и кадре как событие. Возвращает false, если последовательность и кадр не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeEventAtFrame ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeEventMatchingDistance ``

Вычисляет атрибут кадра с плавающей запятой, представляющий расстояние совпадения между атрибутом кадра события и постоянным значением события.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeEventMatchingDistance ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeExp ``

Вычисляет значение exp атрибута кадра. Предполагается, что операция допустима для типа ввода

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeExp ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeExtractPhase ``

Извлекает угол фазы из двух наборов кадров, представляющих начало фазы и середину фазы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeExtractPhase ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeFilterGaussian ``

Применяет фильтр сглаживания Гаусса к значениям в каждом диапазоне атрибута кадра. Предполагается, что тип совместим

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeFilterGaussian ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeFilterMajorityVote ``

Применяет фильтр голосования большинства к значениям в каждом диапазоне атрибута кадра. Предполагается, что тип совместим

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeFilterMajorityVote ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeFilterSavGol ``

Применяет фильтр SavGol к значениям в каждом диапазоне атрибута кадра. Предполагается, что тип совместим

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeFilterSavGol ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeFitTransform ``

Подгоняет преобразование по заданным атрибутам положения и направления

@param Database                                                      Используемая база данных
@param FrameRanges                                           Используемые диапазоны кадров в базе данных
@param FitLocations                                          Массив атрибутов для вычисления положений, используемых для подгонки
@param FitForwardDirections                          Массив атрибутов для вычисления направлений вперёд, используемых для подгонки
@param FitRightDirections                            Массив атрибутов для вычисления направлений вправо, используемых для подгонки
@param FitUpDirections                                       Массив атрибутов для вычисления направлений вверх, используемых для подгонки
@param FitLocationWeights                            Необязательный массив весов, используемых для подгонки положений
@param FitForwardDirectionWeights            Необязательный массив весов, используемых для подгонки направлений вперёд
@param FitRightDirectionWeights                      Необязательный массив весов, используемых для подгонки направлений вправо
@param FitUpDirectionWeights                         Необязательный массив весов, используемых для подгонки направлений вверх

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeFitTransform ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeFloatAtFrame ``

Получить значение заданного FrameAttribute в указанной последовательности и кадре в виде значения с плавающей запятой. Возвращает false, если последовательность и кадр не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeFloatAtFrame ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeFloatAverage ``

Вычисляет среднее значение атрибута кадра с плавающей точкой

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeFloatAverage ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeFloatMinAndMax ``

Вычисляет минимум и максимум атрибута кадра с плавающей запятой

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeFloatMinAndMax ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeFloatToAngleDegrees ``

Преобразует атрибут кадра с плавающей запятой в атрибут кадра угла в градусах

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeFloatToAngleDegrees ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeFloatToAngleRadians ``

Преобразует атрибут кадра с плавающей запятой в атрибут кадра угла в радианах

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeFloatToAngleRadians ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeFloatToBool ``

Преобразует атрибут кадра с плавающей запятой в атрибут кадра с логическим значением

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeFloatToBool ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeFrameRanges ``

Получает диапазоны кадров, связанные с заданным атрибутом кадра

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeFrameRanges ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeFrameRangesEqual ``

Проверяет, равны ли диапазоны кадров, связанные с двумя атрибутами кадра

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeFrameRangesEqual ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeFrameRangesToBool ``

Преобразует диапазоны кадров в атрибут кадра типа Bool

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeFrameRangesToBool ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeFromRotationVector ``

Преобразует атрибут кадра угловой скорости в атрибут кадра поворота.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeFromRotationVector ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeGaussianSmoothedRootTransform ``

Вычисляет корневое преобразование путём проецирования костей на плоскость земли и сглаживания полученных положения и направления с помощью фильтра Гаусса.

@param Database                                                      Используемая база данных
@param FrameRanges                                           Диапазоны в базе данных для использования
@param RootLocationProjectionBoneName        Название кости для проецирования на плоскость земли и использования в качестве корневого положения
@param RootRotationProjectionBoneName        Название кости для проецирования на плоскость земли и использования в качестве корневого поворота
@param RootRotationBoneForwardDirection      Локальное направление вперёд кости для использования в качестве корневого поворота
@param RootForwardDirection                          Локальное направление вперёд желаемого корневого преобразования
@param LocationSmoothingAmount                       Величина сглаживания для проекции корневого положения (в кадрах)
@param RotationSmoothingAmount                       Величина сглаживания для проекции корневого поворота (в кадрах)

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeGaussianSmoothedRootTransform ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeGreaterThanAngleDegrees ``

Сравнивает, больше ли атрибут кадра угла заданного порога в градусах, и возвращает атрибут кадра типа bool

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeGreaterThanAngleDegrees ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeGreaterThanAngleRadians ``

Сравнивает, больше ли атрибут кадра угла заданного порога в радианах, и возвращает атрибут кадра типа bool

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeGreaterThanAngleRadians ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeGreaterThanFloat ``

Сравнивает, больше ли атрибут кадра с плавающей запятой заданного порога, и возвращает атрибут кадра типа bool

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeGreaterThanFloat ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeInertializationMatchingDistance ``

Вычисляет атрибут кадра с плавающей запятой, представляющий расстояние совпадения между некоторыми атрибутами кадра положения и линейной скорости, а также
постоянными положением и скоростью. Вычисляет это расстояние, используя комбинацию максимального смещения скорости, которое может быть получено в результате инертизации,
и интеграл смещения, полученного в результате инертизации.

В общем случае это даёт более «качественную» метрику расстояния, чем простое независимое сравнение положений и скоростей, поскольку учитывает тот факт,
что некоторые смещения скоростей действительно могут лучше корректировать смещения положений во время инертизации.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeInertializationMatchingDistance ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeIntersection ``

Возвращает пересечение атрибута кадра и некоторого набора диапазонов.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeIntersection ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeInverseMultiply ``

Вычисляет inv(A) x B для двух атрибутов кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeInverseMultiply ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeInvert ``

Инвертирует атрибут кадра. Предполагается, что типы можно инвертировать. Для атрибутов с плавающей запятой вычисляется 1/A

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeInvert ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeLength ``

Вычисляет длину вектора атрибута кадра. Предполагается, что тип имеет осмысленную длину

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeLength ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeLessThanAngleDegrees ``

Сравнивает, меньше ли атрибут кадра угла заданного порога в градусах, и возвращает атрибут кадра типа bool

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeLessThanAngleDegrees ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeLessThanAngleRadians ``

Сравнивает, меньше ли атрибут кадра угла заданного порога в радианах, и возвращает атрибут кадра типа bool

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeLessThanAngleRadians ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeLessThanFloat ``

Сравнивает, меньше ли атрибут кадра с плавающей запятой заданного порога, и возвращает атрибут кадра типа bool

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeLessThanFloat ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeLinearVelocitiesAtFrame ``

Получить выборку заданных FrameAttributes в указанной последовательности и кадре в виде массива линейных скоростей. Возвращает false, если последовательность и кадр не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeLinearVelocitiesAtFrame ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeLinearVelocityAtFrame ``

Получить образец заданного FrameAttribute в указанной последовательности и кадре как линейную скорость. Возвращает false, если последовательность и кадр не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeLinearVelocityAtFrame ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeLocationAtFrame ``

Получить образец заданного FrameAttribute в указанной последовательности и кадре как местоположение. Возвращает false, если последовательность и кадр не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeLocationAtFrame ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeLocationAverage ``

Вычисляет среднее значение атрибута кадра местоположения

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeLocationAverage ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeLocationDistanceTraveled ``

Вычисляет среднее, стандартное отклонение, минимальное и максимальное пройдённое расстояние по каждому диапазону в атрибуте кадра положения

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeLocationDistanceTraveled ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeLocationMatchingDistance ``

Вычисляет атрибут кадра с плавающей запятой, представляющий расстояние совпадения между некоторым атрибутом кадра местоположения и постоянным значением местоположения.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeLocationMatchingDistance ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeLocationMeanAndStd ``

Вычисляет среднее значение и стандартное отклонение атрибута кадра расположения

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeLocationMeanAndStd ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeLocationToDirection ``

Преобразует атрибут кадра положения в атрибут кадра направления (нормализуя результат)

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeLocationToDirection ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeLocationsAtFrame ``

Получить выборку заданных FrameAttributes в указанной последовательности и кадре в виде массива местоположений. Возвращает false, если последовательность и кадр не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeLocationsAtFrame ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeLog ``

Вычисляет значение log атрибута кадра. Предполагается, что операция допустима для типа ввода

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeLog ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeMax ``

Вычисляет максимум по компонентам двух атрибутов кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeMax ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeMaxFloat ``

Вычисляет покомпонентный максимум атрибута кадра и значения с плавающей запятой. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeMaxFloat ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeMin ``

Вычисляет минимум по компонентам для двух атрибутов кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeMin ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeMinFloat ``

Вычисляет минимум по компонентам атрибута кадра и значения с плавающей запятой. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeMinFloat ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeMultiply ``

Умножает два атрибута кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeMultiply ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeMultiplyFloat ``

Умножает атрибут кадра на постоянное значение с плавающей запятой. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeMultiplyFloat ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeMultiplyInverse ``

Вычисляет A x inv(B) для двух атрибутов кадра. Это то же самое, что деление. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeMultiplyInverse ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeMultiplyQuat ``

Умножает атрибут кадра на постоянное значение кватерниона. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeMultiplyQuat ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeMultiplyTransform ``

Умножает атрибут кадра на постоянное значение преобразования. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeMultiplyTransform ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeMultiplyVector ``

Умножает атрибут кадра на постоянное значение вектора. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeMultiplyVector ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeNegate ``

Инвертирует атрибут кадра. Предполагается, что типы можно отрицать

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeNegate ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeNot ``

Вычисляет логическое НЕ атрибута кадра типа bool

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeNot ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeOr ``

Вычисляет логическое ИЛИ двух атрибутов кадра типа bool

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeOr ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeOutlierFrameRanges ``

Вычисляет диапазоны кадров по заданному набору диапазонов CheckFrameRanges, которые могут содержать выбросы или сбои в позе персонажа.

@param Database                                                      База данных для проверки на наличие выбросов
@param FrameRanges                                           Диапазоны в базе данных для проверки на наличие выбросов
@param Padding                                                       Отступ, применяемый к возвращаемым диапазонам выбросов в кадрах
@param Threshold                                                     Количество кратных стандартного отклонения от среднего значения, которое следует считать выбросом
@param LocationMinimumDifference                     Минимальная разница от среднего значения (в см) для положений костей, которую следует считать выбросом
@param RotationMinimumDifference                     Минимальная разница от среднего значения (в градусах) для поворотов костей, которую следует считать выбросом
@param ScaleMinimumDifference                        Минимальная разница от среднего значения для масштабов костей, которую следует считать выбросом
@param LinearVelocityMinimumDifference       Минимальная разница от среднего значения (в см/с) для линейных скоростей костей, которую следует считать выбросом
@param AngularVelocityMinimumDifference      Минимальная разница от среднего значения (в град/с) для угловых скоростей костей, которую следует считать выбросом
@param ScalarVelocityMinimumDifference       Минимальная разница от среднего значения для скалярных скоростей костей, которую следует считать выбросом

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeOutlierFrameRanges ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributePitch ``

Извлекает компонент наклона атрибута кадра вращения.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributePitch ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeProduct ``

Вычисляет произведение нескольких атрибутов кадра. Предполагается, что все имеют одинаковый тип

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeProduct ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeProject ``

Проецирует атрибут кадра на заданный вектор. Предполагается, что тип совместим

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeProject ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeQuatDivide ``

Делит атрибут кадра на постоянное значение кватерниона. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeQuatDivide ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeQuatMultiply ``

Умножает атрибут кадра на постоянное значение кватерниона. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeQuatMultiply ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeQuatRotate ``

Поворачивает векторный атрибут кадра на заданный поворот

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeQuatRotate ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeQuatUnrotate ``

Разворачивает векторный атрибут кадра на заданный поворот

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeQuatUnrotate ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeRepeatFirstInRange ``

Создаёт атрибут кадра, который повторяет первое значение в каждом диапазоне для остальной части диапазона.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeRepeatFirstInRange ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeRoll ``

Извлекает компонент крена атрибута кадра вращения.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeRoll ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeRotate ``

Поворачивает векторный атрибут кадра на заданный атрибут кадра поворота

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeRotate ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeRotateAndAdd ``

Поворачивает и добавляет векторный атрибут кадра с помощью заданных атрибутов кадра добавления и поворота

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeRotateAndAdd ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeRotateDirection ``

Поворачивает заданное постоянное направление с помощью атрибута кадра поворота

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeRotateDirection ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeRotationAngleTraveled ``

Вычисляет среднее значение, стандартное отклонение, минимальный и максимальный угол поворота (в градусах) по каждому диапазону в атрибуте кадра вращения

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeRotationAngleTraveled ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeRotationAtFrame ``

Получить образец заданного FrameAttribute в указанной последовательности и кадре как поворот. Возвращает false, если последовательность и кадр не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeRotationAtFrame ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeRotationBetweenDirection ``

Вычисляет вращение между заданным атрибутом кадра направления и предоставленным постоянным направлением

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeRotationBetweenDirection ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeRotationMatchingDistance ``

Вычисляет поворот между заданным атрибутом кадра направления и предоставленным постоянным направлением.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeRotationMatchingDistance ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeRotationMeanAndStd ``

Вычисляет среднее значение и стандартное отклонение (представленные как угловая скорость) атрибута кадра вращения

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeRotationMeanAndStd ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleAngleDegrees ``

Получить образец заданного FrameAttribute в указанной последовательности и в указанное время как угол в градусах. Возвращает false, если последовательность и время не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleAngleDegrees ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleAngleRadians ``

Получить образец заданного FrameAttribute в указанной последовательности и в указанное время как угол в радианах. Возвращает false, если последовательность и время не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleAngleRadians ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleAngularVelocity ``

Получить образец заданного FrameAttribute в указанной последовательности и в указанное время как угловую скорость. Возвращает false, если последовательность и время не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleAngularVelocity ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleBool ``

Получить значение заданного FrameAttribute в указанной последовательности и в указанное время как логическое значение. Возвращает false, если последовательность и время не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleBool ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleDirection ``

Получить образец заданного FrameAttribute в указанной последовательности и в указанное время как направление. Возвращает false, если последовательность и время не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleDirection ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleDirections ``

Получить выборку заданных FrameAttributes в указанной последовательности и в указанное время в виде массива направлений. Возвращает false, если последовательность и время не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleDirections ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleEvent ``

Получить значение заданного FrameAttribute в указанной последовательности и в указанное время как событие. Возвращает false, если последовательность и время не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleEvent ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleFloat ``

Получить значение заданного FrameAttribute в указанной последовательности и в указанное время как значение с плавающей запятой. Возвращает false, если последовательность и время не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleFloat ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleFloatRange ``

Получить образец заданного FrameAttribute в указанной последовательности и диапазоне времени как значение с плавающей запятой.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleFloatRange ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleLinearVelocities ``

Получить выборку заданных FrameAttributes в указанной последовательности и в указанное время в виде массива линейных скоростей. Возвращает false, если последовательность и время не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleLinearVelocities ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleLinearVelocity ``

Получить образец заданного FrameAttribute в указанной последовательности и в указанное время как линейную скорость. Возвращает false, если последовательность и время не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleLinearVelocity ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleLocation ``

Получить образец заданного FrameAttribute в указанной последовательности и в указанное время как местоположение. Возвращает false, если последовательность и время не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleLocation ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleLocations ``

Получить выборку заданных FrameAttributes в указанной последовательности и в указанное время в виде массива местоположений. Возвращает false, если последовательность и время не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleLocations ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleRotation ``

Получить образец заданного FrameAttribute в указанной последовательности и в указанное время как поворот. Возвращает false, если последовательность и время не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleRotation ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleScalarVelocity ``

Получить образец заданного FrameAttribute в указанной последовательности и в указанное время как скалярную скорость. Возвращает false, если последовательность и время не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleScalarVelocity ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleScale ``

Получить образец заданного FrameAttribute в указанной последовательности и в указанное время как масштаб. Возвращает false, если последовательность и время не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleScale ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleTransform ``

Получить образец заданного FrameAttribute в указанной последовательности и в указанное время как преобразование. Возвращает false, если последовательность и время не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSampleTransform ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSavGolSmoothedRootTransform ``

Вычисляет корневое преобразование путём проецирования костей на плоскость земли и сглаживания полученных положения и направления с помощью фильтра SavGol.

@param Database                                                      Используемая база данных
@param FrameRanges                                           Диапазоны в базе данных для использования
@param RootLocationProjectionBoneName        Имя кости для проецирования на плоскость земли и использования в качестве корневого положения
@param RootRotationProjectionBoneName        Имя кости для проецирования на плоскость земли и использования в качестве корневого поворота
@param RootRotationBoneForwardDirection      Локальное направление вперёд кости, используемое в качестве корневого поворота
@param RootForwardDirection                          Локальное направление вперёд желаемого корневого преобразования
@param LocationSavGolFrameNum                        Количество кадров, на протяжении которых применяется фильтр SavGol для положения
@param LocationSavGolPolynomialDegree        Степень полинома, используемого для фильтра SavGol положения
@param DirectionSavGolFrameNum                       Количество кадров, на протяжении которых применяется фильтр SavGol для направления
@param DirectionSavGolPolynomialDegree       Степень полинома, используемого для фильтра SavGol направления
@param bGaussianWindowed                                     Применять ли окно с весами Гаусса при аппроксимации полинома SavGol

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSavGolSmoothedRootTransform ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeScalarVelocityAtFrame ``

Получить образец заданного FrameAttribute в указанной последовательности и кадре как скалярную скорость. Возвращает false, если последовательность и кадр не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeScalarVelocityAtFrame ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeScaleAtFrame ``

Получить образец заданного FrameAttribute в указанной последовательности и кадре как масштаб. Возвращает false, если последовательность и кадр не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeScaleAtFrame ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeScaleMeanAndStd ``

Вычисляет среднее значение и логарифм стандартного отклонения атрибута кадра масштаба

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeScaleMeanAndStd ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSelect ``

Выбирает между значениями true и false на основе заданного атрибута кадра логического типа

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSelect ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSin ``

Вычисляет значение sin атрибута кадра. Предполагается, что ввод — это атрибут угла.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSin ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSubtract ``

Вычитает два атрибута кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSubtract ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSubtractAndUnrotate ``

Вычитает и отменяет поворот векторного атрибута кадра с помощью заданных атрибутов кадра вычитания и поворота

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSubtractAndUnrotate ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSubtractAngleDegrees ``

Вычитает постоянное значение угла в градусах из атрибута кадра угла.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSubtractAngleDegrees ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSubtractAngleRadians ``

Вычитает постоянное значение угла в радианах из атрибута кадра угла.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSubtractAngleRadians ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSubtractFloat ``

Вычитает постоянное значение с плавающей запятой из атрибута кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSubtractFloat ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSubtractVector ``

Вычитает постоянное векторное значение из атрибута кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSubtractVector ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeSum ``

Вычисляет сумму нескольких атрибутов кадра. Предполагается, что все имеют одинаковый тип

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeSum ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeToAngleArrayDegrees ``

Преобразует атрибут кадра в массив чисел с плавающей запятой в градусах

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeToAngleArrayDegrees ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeToAngleArrayRadians ``

Преобразует атрибут кадра в массив чисел с плавающей запятой в радианах

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeToAngleArrayRadians ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeToBoolArray ``

Преобразует атрибут кадра в массив логических значений

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeToBoolArray ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeToFloatArray ``

Преобразует атрибут кадра в массив чисел с плавающей запятой

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeToFloatArray ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeToQuatArray ``

Преобразует атрибут кадра в массив кватернионов

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeToQuatArray ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeToRotationVector ``

Преобразует атрибут кадра вращения в атрибут кадра угловой скорости.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeToRotationVector ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeToRotatorArray ``

Преобразует атрибут кадра в массив вращателей

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeToRotatorArray ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeToString ``

Преобразует объект FrameAttribute в строку.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeToString ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeToStringFormat ``

Полностью преобразует объект FrameAttribute в строку.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeToStringFormat ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeToTransformArray ``

Преобразует атрибут кадра в массив преобразований

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeToTransformArray ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeToVectorArray ``

Преобразует атрибут кадра в массив векторов

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeToVectorArray ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeTotalFrameNum ``

Получает общее количество кадров в атрибуте кадра

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeTotalFrameNum ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeTotalRangeNum ``

Получает общее количество диапазонов в атрибуте кадра

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeTotalRangeNum ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeTransformApply ``

Применяет постоянное преобразование к атрибуту кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeTransformApply ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeTransformAtFrame ``

Получить образец заданного FrameAttribute в указанной последовательности и кадре как преобразование. Возвращает false, если последовательность и кадр не входят в диапазоны атрибута кадра.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeTransformAtFrame ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeTransformDivide ``

Делит атрибут кадра на постоянное значение преобразования. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeTransformDivide ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeTransformLocation ``

Получает компонент местоположения атрибута кадра преобразования

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeTransformLocation ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeTransformMultiply ``

Умножает атрибут кадра на постоянное значение преобразования. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeTransformMultiply ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeTransformRotation ``

Получает компонент поворота атрибута кадра преобразования

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeTransformRotation ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeTransformScale ``

Получает компонент масштаба атрибута кадра преобразования

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeTransformScale ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeUnrotate ``

Отменяет поворот векторного атрибута кадра с помощью заданного атрибута кадра поворота

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeUnrotate ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeUnrotateDirection ``

Отменяет поворот заданного постоянного направления с помощью атрибута кадра поворота

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeUnrotateDirection ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeVelocityMatchingDistance ``

Вычисляет атрибут кадра с плавающей запятой, представляющий расстояние совпадения между неким атрибутом кадра скорости и постоянным значением скорости.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeVelocityMatchingDistance ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeVelocityMeanAndStd ``

Вычисляет среднее значение и стандартное отклонение атрибута кадра скорости

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeVelocityMeanAndStd ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeVelocityToDirection ``

Преобразует атрибут кадра скорости в атрибут кадра направления (нормализация результата)

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeVelocityToDirection ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeW ``

Извлекает компонент W атрибута кадра. Предполагается, что тип поддерживает индексацию

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeW ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeWeightedSum ``

Вычисляет взвешенную сумму нескольких атрибутов кадра. Предполагается, что все имеют одинаковый тип

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeWeightedSum ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeX ``

Извлекает компонент X атрибута кадра. Предполагается, что тип поддерживает индексацию

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeX ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeY ``

Извлекает компонент Y атрибута кадра. Предполагается, что тип поддерживает индексацию

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeY ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeYaw ``

Извлекает компонент рыскания атрибута кадра поворота.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeYaw ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributeZ ``

Извлекает компонент Z атрибута кадра. Предполагается, что тип поддерживает индексацию

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributeZ ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributesAdd ``

Добавляет атрибут кадра к нескольким другим атрибутам кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributesAdd ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributesAverageStd ``

Вычисляет среднее значение стандартного отклонения по всем каналам нескольких атрибутов кадра

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributesAverageStd ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributesDivide ``

Делит атрибут кадра на несколько других атрибутов кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributesDivide ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributesInverseMultiply ``

Вычисляет inv(A) x B для массивов атрибутов кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributesInverseMultiply ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributesMultiply ``

Умножает атрибут кадра на несколько других атрибутов кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributesMultiply ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributesMultiplyInverse ``

Вычисляет A x inv(B) для массивов атрибутов кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributesMultiplyInverse ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributesRotate ``

Поворачивает несколько атрибутов кадра с помощью атрибута кадра поворота. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributesRotate ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributesRotateAndAdd ``

Поворачивает и добавляет несколько атрибутов кадра с помощью атрибутов кадра поворота и добавления. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributesRotateAndAdd ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributesSubtract ``

Вычитает атрибут кадра из нескольких других атрибутов кадра. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributesSubtract ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributesSubtractAndUnrotate ``

Вычитает и отменяет поворот нескольких атрибутов кадра с помощью атрибутов кадра вычитания и поворота. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributesSubtractAndUnrotate ``

## `` AnimDatabaseFrameAttributeLibrary:FrameAttributesUnrotate ``

Отменяет поворот нескольких атрибутов кадра с помощью атрибута кадра поворота. Предполагается, что типы совместимы

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:FrameAttributesUnrotate ``

## `` AnimDatabaseFrameAttributeLibrary:MakeAngleFrameAttributeFromConstantDegrees ``

Создаёт атрибут кадра угла из заданных диапазонов, заполненный указанным значением в градусах.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeAngleFrameAttributeFromConstantDegrees ``

## `` AnimDatabaseFrameAttributeLibrary:MakeAngleFrameAttributeFromConstantRadians ``

Создаёт атрибут кадра угла из заданных диапазонов, заполненный указанным значением в радианах.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeAngleFrameAttributeFromConstantRadians ``

## `` AnimDatabaseFrameAttributeLibrary:MakeAngleFrameAttributeFromFloatDegrees ``

Создаёт атрибут кадра угла из атрибута кадра с плавающей запятой со значениями в градусах

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeAngleFrameAttributeFromFloatDegrees ``

## `` AnimDatabaseFrameAttributeLibrary:MakeAngleFrameAttributeFromFloatRadians ``

Создаёт атрибут кадра угла из атрибута кадра с плавающей запятой со значениями в радианах

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeAngleFrameAttributeFromFloatRadians ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalAngularVelocityFrameAttribute ``

Создаёт атрибут кадра угловой скорости из глобальной угловой скорости кости

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalAngularVelocityFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalAngularVelocityFrameAttributeFromName ``

Создаёт атрибут кадра линейной скорости из глобальной линейной скорости кости, заданной по имени

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalAngularVelocityFrameAttributeFromName ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalDirectionAtNearestFramesFrameAttribute ``

Вычисляет глобальное направление кости в ближайшем кадре из набора Frames

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalDirectionAtNearestFramesFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalDirectionFrameAttribute ``

Создаёт атрибут кадра направления из глобального направления кости

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalDirectionFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalDirectionFrameAttributeFromName ``

Создаёт атрибут кадра направления из глобального направления кости, заданной по имени

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalDirectionFrameAttributeFromName ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalDirectionFrameAttributes ``

Создаёт атрибуты кадра направления из глобального направления костей

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalDirectionFrameAttributes ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalDirectionFrameAttributesFromNames ``

Создаёт атрибуты кадра направления из глобального направления костей, заданных по имени

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalDirectionFrameAttributesFromNames ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalFrameAttributes ``

Общая функция для вычисления атрибутов кости в пространстве мира. Выводит различные массивы атрибутов кадра на основе переданных
индексов костей. Это наиболее эффективный способ вычисления нескольких глобальных атрибутов костей, поскольку он объединяет все необходимые индексы костей в один большой массив,
один раз вычисляет данные позы в анимационных последовательностях, извлекая информацию для этих костей, а затем выполняет только то подмножество прямой
кинематики, которое требуется для извлечения нужных свойств.

Поскольку вычисление данных анимации для всей базы данных анимации может быть относительно медленным, рекомендуется по возможности использовать эту функцию,
а не более удобные отдельные функции для вычисления атрибутов костей.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalFrameAttributes ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalLinearVelocityFrameAttribute ``

Создаёт атрибут кадра линейной скорости из глобальной линейной скорости кости

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalLinearVelocityFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalLinearVelocityFrameAttributeFromName ``

Создаёт атрибут кадра линейной скорости из глобальной линейной скорости кости, заданной по имени

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalLinearVelocityFrameAttributeFromName ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalLocationAndLinearVelocityFrameAttribute ``

Создаёт атрибут кадра местоположения и линейной скорости из глобального местоположения и линейной скорости кости

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalLocationAndLinearVelocityFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalLocationAndLinearVelocityFrameAttributeFromName ``

Создаёт атрибут кадра местоположения и линейной скорости из глобального местоположения и линейной скорости кости, заданных по имени

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalLocationAndLinearVelocityFrameAttributeFromName ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalLocationAtNearestFramesFrameAttribute ``

Вычисляет глобальное местоположение кости в ближайшем кадре из набора Frames

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalLocationAtNearestFramesFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalLocationFrameAttribute ``

Создаёт атрибут кадра местоположения из глобального местоположения кости

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalLocationFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalLocationFrameAttributeFromName ``

Создаёт атрибут кадра местоположения из глобального местоположения кости, заданной по имени

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalLocationFrameAttributeFromName ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalLocationFrameAttributes ``

Создаёт атрибуты кадра местоположения из глобального местоположения костей

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalLocationFrameAttributes ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalLocationFrameAttributesFromNames ``

Создаёт атрибуты кадра местоположения из глобального местоположения костей, заданных по имени

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalLocationFrameAttributesFromNames ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalRotationFrameAttribute ``

Создаёт атрибут кадра вращения из глобального вращения кости

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalRotationFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalRotationFrameAttributeFromName ``

Создаёт атрибут кадра вращения из глобального вращения кости, заданного по названию

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalRotationFrameAttributeFromName ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalTransformFrameAttribute ``

Создаёт атрибут кадра преобразования из глобального преобразования кости

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalTransformFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalTransformFrameAttributeFromName ``

Создаёт атрибут кадра преобразования из глобального преобразования кости, заданной по имени

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalTransformFrameAttributeFromName ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalTransformFrameAttributes ``

Общая функция для вычисления преобразований костей в пространстве мира. Выводит атрибуты кадра на основе переданных индексов костей. Это
самый эффективный способ вычисления нескольких глобальных атрибутов преобразования костей, поскольку он объединяет все необходимые индексы костей в один большой массив, один раз 
оценивает данные позы в последовательностях анимации, извлекая информацию для этих костей, а затем выполняет только подмножество прямой
кинематики, необходимое для извлечения нужных свойств.

Поскольку вычисление данных анимации для всей базы данных анимации может быть относительно медленным, рекомендуется
по возможности использовать эту функцию вместо более удобных отдельных функций для вычисления атрибутов преобразования кости.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalTransformFrameAttributes ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalTransformFrameAttributesFromNames ``

Общая функция для вычисления преобразований костей в пространстве мира. Выводит атрибуты кадра на основе переданных названий костей. Это
самый эффективный способ вычисления нескольких глобальных атрибутов преобразования костей, поскольку он объединяет все необходимые названия костей в один большой массив,
оценивает данные позы в последовательностях анимации после извлечения информации для этих костей, а затем выполняет только подмножество прямой
кинематики, необходимое для извлечения нужных свойств.

Поскольку вычисление данных анимации для всей базы данных анимации может быть относительно медленным, рекомендуется
по возможности использовать эту функцию вместо более удобных отдельных функций для вычисления атрибутов преобразования кости.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneGlobalTransformFrameAttributesFromNames ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneLocalFrameAttributes ``

Общая функция для вычисления атрибутов кости в локальном пространстве. Выводит различные массивы атрибутов кадра на основе переданных
индексов костей. Это наиболее эффективный способ вычисления нескольких локальных атрибутов костей, поскольку он объединяет все необходимые индексы костей в один большой массив,
один раз вычисляет данные позы в анимационных последовательностях, извлекая информацию для этих костей.

Поскольку вычисление данных анимации для всей базы данных анимации может быть относительно медленным, рекомендуется по возможности использовать эту функцию,
а не более удобные отдельные функции для вычисления атрибутов костей.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneLocalFrameAttributes ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneLocalLocationFrameAttribute ``

Создаёт атрибут кадра местоположения из локального местоположения кости

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneLocalLocationFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneLocalLocationFrameAttributeFromName ``

Создаёт атрибут кадра местоположения из локального местоположения кости, заданного по имени

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneLocalLocationFrameAttributeFromName ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneLocalRotationFrameAttribute ``

Создаёт атрибут кадра поворота из локального поворота кости

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneLocalRotationFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneLocalRotationFrameAttributeFromName ``

Создаёт атрибут кадра поворота из локального поворота кости, заданного по имени

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneLocalRotationFrameAttributeFromName ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneLocalScaleFrameAttribute ``

Создаёт атрибут кадра масштабирования из локального масштаба кости

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneLocalScaleFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneLocalScaleFrameAttributeFromName ``

Создаёт атрибут кадра масштаба из локального масштаба кости, указанного по имени

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneLocalScaleFrameAttributeFromName ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneLocalTransformFrameAttribute ``

Создаёт атрибут кадра местоположения из локального преобразования кости

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneLocalTransformFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneLocalTransformFrameAttributeFromName ``

Создаёт атрибут кадра местоположения из локального преобразования кости, заданного по имени

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneLocalTransformFrameAttributeFromName ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoneLocalTransformFrameAttributes ``

Общая функция для вычисления преобразований костей в локальном пространстве. Выводит атрибуты кадра на основе переданных индексов костей. Это
наиболее эффективный способ вычисления нескольких локальных атрибутов преобразования костей, поскольку он объединяет все необходимые индексы костей в один большой массив,
один раз вычисляет данные позы в анимационных последовательностях, извлекая информацию для этих костей.

Поскольку вычисление данных анимации для всей базы данных анимации может быть относительно медленным, рекомендуется
по возможности использовать эту функцию вместо более удобных отдельных функций для вычисления атрибутов преобразования кости.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoneLocalTransformFrameAttributes ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributeFromActiveRanges ``

Создаёт атрибут кадра типа bool, который имеет значение true, если кадр содержится в заданном Active FrameRangeSet, и false в противном случае

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributeFromActiveRanges ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributeFromAnimNotifyState ``

Создаёт атрибут кадра типа bool из заданных диапазонов, который имеет значение true, когда указанное NotifyState активно, и false во всех остальных случаях

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributeFromAnimNotifyState ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributeFromConstant ``

Создать атрибут диапазона кадров типа bool из заданных диапазонов и постоянного значения

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributeFromConstant ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributeFromCurveActive ``

Создаёт атрибут кадра типа bool из заданных диапазонов, который имеет значение true, если указанная кривая присутствует в данных, и false во всех остальных случаях

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributeFromCurveActive ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributeFromFalse ``

Создать атрибут диапазона кадров типа bool из заданных диапазонов, установив для всех кадров значение false

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributeFromFalse ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributeFromMirrored ``

Создаёт атрибут кадра типа bool, который имеет значение true, если кадр зеркально отражён, и false в противном случае

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributeFromMirrored ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributeFromNotMirrored ``

Создаёт атрибут кадра типа bool, который имеет значение true, если кадр НЕ зеркально отражён, и false в противном случае

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributeFromNotMirrored ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributeFromTrue ``

Создать атрибут диапазона кадров типа bool из заданных диапазонов, установив для всех кадров значение true

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributeFromTrue ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributesFromActiveRanges ``

Создаёт несколько атрибутов кадра типа bool, которые имеют значение true, если кадр содержится в указанных Active FrameRangeSets, и false в противном случае

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributesFromActiveRanges ``

## `` AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributesFromCurvesActive ``

Создаёт набор атрибутов кадра типа bool из заданных диапазонов, которые имеют значение true, если указанные кривые присутствуют в данных, и false во всех остальных случаях

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeBoolFrameAttributesFromCurvesActive ``

## `` AnimDatabaseFrameAttributeLibrary:MakeDirectionFrameAttribute ``

Создаёт атрибут кадра направления из атрибутов X, Y и Z.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeDirectionFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeDirectionFrameAttributeFromConstant ``

Создаёт атрибут кадра направления из заданных диапазонов, заполненный указанным значением.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeDirectionFrameAttributeFromConstant ``

## `` AnimDatabaseFrameAttributeLibrary:MakeEmptyFrameAttribute ``

Создать пустой атрибут кадра

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeEmptyFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeEventFrameAttribute ``

Создаёт атрибут кадра события из заданных диапазонов в моменты времени заданных кадров

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeEventFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeEventFrameAttributeAtRangeEnds ``

Создаёт атрибут кадра события из заданных диапазонов в моменты окончания заданных EventFrameRanges

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeEventFrameAttributeAtRangeEnds ``

## `` AnimDatabaseFrameAttributeLibrary:MakeEventFrameAttributeAtRangeStarts ``

Создаёт атрибут кадра события из заданных диапазонов в моменты начала заданных EventFrameRanges

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeEventFrameAttributeAtRangeStarts ``

## `` AnimDatabaseFrameAttributeLibrary:MakeEventFrameAttributeFromAnimNotify ``

Создаёт атрибут кадра события из заданных диапазонов в моменты времени заданных уведомлений анимации

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeEventFrameAttributeFromAnimNotify ``

## `` AnimDatabaseFrameAttributeLibrary:MakeEventFrameAttributeFromAnimNotifyStateEnds ``

Создаёт атрибут кадра события из заданных диапазонов в моменты окончания заданных состояний уведомлений анимации

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeEventFrameAttributeFromAnimNotifyStateEnds ``

## `` AnimDatabaseFrameAttributeLibrary:MakeEventFrameAttributeFromAnimNotifyStateStarts ``

Создаёт атрибут кадра события из заданных диапазонов в моменты начала заданных состояний уведомлений анимации

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeEventFrameAttributeFromAnimNotifyStateStarts ``

## `` AnimDatabaseFrameAttributeLibrary:MakeEventFrameAttributeFromAnimNotifyUnion ``

Создаёт атрибут кадра события из заданных диапазонов в моменты времени заданных уведомлений анимации

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeEventFrameAttributeFromAnimNotifyUnion ``

## `` AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributeFromConstant ``

Создаёт атрибут кадра с плавающей запятой из заданных диапазонов, заполненный указанным значением.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributeFromConstant ``

## `` AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributeFromCurve ``

Создаёт атрибут кадра с плавающей запятой из заданных диапазонов, используя заданное название кривой. Если кривая отсутствует в анимациях, будет использоваться значение по умолчанию 0.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributeFromCurve ``

## `` AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributeFromCurveWhenActive ``

Создаёт атрибут кадра с плавающей запятой, используя заданное название кривой. Если кривая отсутствует в базе данных, атрибут будет неактивен.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributeFromCurveWhenActive ``

## `` AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributeFromNearestFrameSequenceTimes ``

Создаёт атрибут кадра с плавающей запятой, в котором значение атрибута задаётся временем последовательности ближайшего кадра в наборе Frames. Если диапазон не содержит кадра из набора Frames, время равно 0,0

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributeFromNearestFrameSequenceTimes ``

## `` AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributeFromOne ``

Создаёт атрибут кадра с плавающей запятой из заданных диапазонов, заполненный единицей.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributeFromOne ``

## `` AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributeFromRangeTimes ``

Создаёт атрибут кадра с плавающей запятой, в котором значение атрибута задаётся временем с начала диапазона для каждого кадра в каждом диапазоне набора.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributeFromRangeTimes ``

## `` AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributeFromSequenceTimes ``

Создаёт атрибут кадра с плавающей запятой, в котором значение атрибута задаётся временем последовательности для каждого кадра в каждом диапазоне набора.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributeFromSequenceTimes ``

## `` AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributeFromUniformRandom ``

Создаёт атрибут кадра, имеющего значение с плавающей запятой, из равномерного распределения.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributeFromUniformRandom ``

## `` AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributeFromZero ``

Создаёт атрибут кадра с плавающей запятой из заданных диапазонов, заполненный нулём.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributeFromZero ``

## `` AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributesFromCurves ``

Создаёт несколько атрибутов кадра с плавающей запятой из заданных диапазонов и названий кривых. Если кривая отсутствует в анимациях, будет использоваться значение по умолчанию 0.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributesFromCurves ``

## `` AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributesFromCurvesWhenActive ``

Создаёт несколько атрибутов кадра с плавающей запятой из заданных диапазонов и названий кривых. Если кривая отсутствует в анимациях, атрибут будет неактивен.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeFloatFrameAttributesFromCurvesWhenActive ``

## `` AnimDatabaseFrameAttributeLibrary:MakeFrameAttributeFromClass ``

Создать атрибут кадра, используя заданную функцию UAnimDatabaseFrameAttributeFunction

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeFrameAttributeFromClass ``

## `` AnimDatabaseFrameAttributeLibrary:MakeFrameAttributeFromFunction ``

Создать атрибут кадра, используя заданную функцию UAnimDatabaseFrameAttributeFunction

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeFrameAttributeFromFunction ``

## `` AnimDatabaseFrameAttributeLibrary:MakeFrameAttributesFromClasses ``

Создать атрибуты кадра, используя заданный массив UAnimDatabaseFrameAttributeFunctions

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeFrameAttributesFromClasses ``

## `` AnimDatabaseFrameAttributeLibrary:MakeFrameAttributesFromClassesMap ``

Создать атрибуты кадра, используя заданную карту функций UAnimDatabaseFrameAttributeFunctions

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeFrameAttributesFromClassesMap ``

## `` AnimDatabaseFrameAttributeLibrary:MakeFrameAttributesFromCurves ``

Создаёт атрибуты кадра для значений кривой, скоростей кривой и признака активности кривой на основе набора заданных кривых

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeFrameAttributesFromCurves ``

## `` AnimDatabaseFrameAttributeLibrary:MakeFrameAttributesFromFunctions ``

Создаёт атрибуты кадра с помощью указанных UAnimDatabaseFrameAttributeFunctions

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeFrameAttributesFromFunctions ``

## `` AnimDatabaseFrameAttributeLibrary:MakeGlobalDirectionBetweenBonesFrameAttribute ``

Создаёт атрибут кадра направления из глобального вектора между костями

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeGlobalDirectionBetweenBonesFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeGlobalDirectionBetweenBonesFrameAttributeFromNames ``

Создаёт атрибут кадра направления из глобального вектора между костями, заданными по имени

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeGlobalDirectionBetweenBonesFrameAttributeFromNames ``

## `` AnimDatabaseFrameAttributeLibrary:MakeLocationFrameAttribute ``

Создаёт атрибут кадра положения из атрибутов X, Y и Z.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeLocationFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeLocationFrameAttributeFromConstant ``

Создаёт атрибут кадра местоположения из заданных диапазонов, заполненный указанным значением.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeLocationFrameAttributeFromConstant ``

## `` AnimDatabaseFrameAttributeLibrary:MakeLocationTrajectoryFrameAttribute ``

Создаёт массив атрибутов кадра местоположения для корня в заданные моменты времени в будущем

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeLocationTrajectoryFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeLookAtTrajectoryFrameAttribute ``

Создаёт массив атрибутов кадра местоположения и направления для корневого местоположения и направления взгляда указанной кости в заданные
моменты выборки в будущем

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeLookAtTrajectoryFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeNullFrameAttribute ``

Создать пустой атрибут кадра для заданных диапазонов

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeNullFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakePoseFrameAttribute ``

Создаёт массивы атрибутов кадра для позы на основе указанных индексов костей

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakePoseFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRandomBoolFrameAttribute ``

Создаёт логический атрибут кадра для заданных диапазонов, где каждое значение истинности выбирается случайным образом

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRandomBoolFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRandomBoolFrameAttributes ``

Создаёт несколько случайных логических атрибутов кадра из заданного набора диапазонов

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRandomBoolFrameAttributes ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRootAngularVelocityFrameAttribute ``

Создаёт атрибут кадра угловой скорости на основе угловой скорости корня персонажа в заданных диапазонах кадров

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRootAngularVelocityFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRootDirectionAtRangeEndFrameAttribute ``

Создаёт атрибут кадра направления на основе направления корня персонажа в конце диапазона для каждого диапазона в заданных диапазонах кадров

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRootDirectionAtRangeEndFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRootDirectionAtRangeStartFrameAttribute ``

Создаёт атрибут кадра направления на основе направления корня персонажа в начале диапазона для каждого из заданных диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRootDirectionAtRangeStartFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRootDirectionFrameAttribute ``

Создаёт атрибут кадра направления на основе направления корня персонажа в заданных диапазонах кадров

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRootDirectionFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRootLinearVelocityFrameAttribute ``

Создаёт атрибут кадра линейной скорости на основе линейной скорости корня персонажа в заданных диапазонах кадров

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRootLinearVelocityFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRootLocalLookAtTrajectoryFrameAttributeAndScale ``

Создаёт атрибуты кадра траектории взгляда, преобразованные в локальное пространство относительно местоположения и поворота корня персонажа. Вычисляет общий масштаб
местоположений, что полезно для масштабирования затрат на расстояние при сопоставлении.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRootLocalLookAtTrajectoryFrameAttributeAndScale ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRootLocalPoseFrameAttributeAndScale ``

Создаёт массивы атрибутов кадра для позы из заданных индексов костей, преобразованных в локальное пространство относительно положения и поворота корня,
а затем вычисляет общий масштаб положений и скоростей.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRootLocalPoseFrameAttributeAndScale ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRootLocalTrajectoryFrameAttributeAndScale ``

Создаёт атрибуты кадра траектории, преобразованные в локальное пространство относительно положения и поворота корня персонажа. Вычисляет общий масштаб местоположений, 
что полезно для масштабирования затрат на расстояние при сопоставлении.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRootLocalTrajectoryFrameAttributeAndScale ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRootLocationAndDirectionAtRangeEndFrameAttribute ``

Создаёт атрибут кадра местоположения и направления на основе местоположения и направления корня персонажа в конце диапазона для каждого из 
заданных диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRootLocationAndDirectionAtRangeEndFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRootLocationAndDirectionFrameAttribute ``

Создаёт атрибут кадра местоположения и направления на основе местоположения и направления корня персонажа в указанных диапазонах кадров

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRootLocationAndDirectionFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRootLocationAndRotationFrameAttribute ``

Создаёт атрибут кадра местоположения и поворота на основе местоположения и поворота корня персонажа в заданных диапазонах кадров

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRootLocationAndRotationFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRootLocationAtRangeEndFrameAttribute ``

Создаёт атрибут кадра местоположения на основе местоположения корня персонажа в конце диапазона для каждого из заданных диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRootLocationAtRangeEndFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRootLocationAtRangeStartFrameAttribute ``

Создаёт атрибут кадра местоположения на основе местоположения корня персонажа в начале диапазона для каждого из заданных диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRootLocationAtRangeStartFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRootLocationFrameAttribute ``

Создаёт атрибут кадра местоположения на основе местоположения корня персонажа в заданных диапазонах кадров

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRootLocationFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRootRotationFrameAttribute ``

Создаёт атрибут кадра поворота на основе поворота корня персонажа в заданных диапазонах кадров

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRootRotationFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRootTransformAtSequenceStartFrameAttribute ``

Создаёт атрибут кадра преобразования на основе преобразования корня персонажа в начале каждой последовательности

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRootTransformAtSequenceStartFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRootTransformFrameAttribute ``

Создаёт атрибут кадра преобразования на основе преобразования корня персонажа в заданных диапазонах кадров

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRootTransformFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRotationFrameAttribute ``

Создаёт атрибут кадра вращения из поворота, наклона и крена.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRotationFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRotationFrameAttributeFromBasisDirections ``

Создаёт атрибут кадра вращения из набора базовых направлений.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRotationFrameAttributeFromBasisDirections ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRotationFrameAttributeFromConstant ``

Создаёт атрибут кадра поворота из заданных диапазонов, заполненный указанным значением.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRotationFrameAttributeFromConstant ``

## `` AnimDatabaseFrameAttributeLibrary:MakeRotationFrameAttributeFromConstantQuat ``

Создаёт атрибут кадра поворота из заданных диапазонов, заполненный указанным значением.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeRotationFrameAttributeFromConstantQuat ``

## `` AnimDatabaseFrameAttributeLibrary:MakeScaleFrameAttribute ``

Создаёт атрибут кадра масштабирования из атрибутов X, Y и Z.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeScaleFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeScaleFrameAttributeFromConstant ``

Создаёт атрибут кадра масштаба из заданных диапазонов, заполненный указанным значением.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeScaleFrameAttributeFromConstant ``

## `` AnimDatabaseFrameAttributeLibrary:MakeTrajectoryFrameAttribute ``

Создаёт массив атрибутов кадра местоположения и направления для корня в указанные моменты выборки в будущем.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeTrajectoryFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeTransformFrameAttribute ``

Создаёт атрибут кадра преобразования из заданных атрибутов кадра местоположения, поворота и масштаба

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeTransformFrameAttribute ``

## `` AnimDatabaseFrameAttributeLibrary:MakeTransformFrameAttributeFromConstant ``

Создаёт атрибут кадра преобразования из заданных диапазонов кадров, заполненных постоянным значением

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeTransformFrameAttributeFromConstant ``

## `` AnimDatabaseFrameAttributeLibrary:MakeTransformFrameAttributeFromIdentity ``

Создаёт атрибут кадра преобразования из заданных диапазонов кадров, заполненных единичным преобразованием.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeTransformFrameAttributeFromIdentity ``

## `` AnimDatabaseFrameAttributeLibrary:MakeTransformFrameAttributeNoScale ``

Создаёт атрибут кадра преобразования из заданных атрибутов кадра местоположения и поворота.

`` /Script/AnimDatabase.AnimDatabaseFrameAttributeLibrary:MakeTransformFrameAttributeNoScale ``

## `` AnimDatabaseFrameRangesFunction:MakeFrameRanges ``

Обратный вызов, который конструирует набор FrameRanges из UAnimDatabase

`` /Script/AnimDatabase.AnimDatabaseFrameRangesFunction:MakeFrameRanges ``

## `` AnimDatabaseFrameRangesLibrary:FindAllAnimNotifyStateClasses ``

Находит все классы AnimNotifyState, которые являются подклассами указанного базового класса (исключая его). Возвращает только классы, загруженные в память.

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FindAllAnimNotifyStateClasses ``

## `` AnimDatabaseFrameRangesLibrary:FindAnimNotifyClassesInFrameRanges ``

Находит все классы уведомлений анимации в заданных диапазонах кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FindAnimNotifyClassesInFrameRanges ``

## `` AnimDatabaseFrameRangesLibrary:FindAnimNotifyStateClassesInFrameRanges ``

Находит все классы состояний уведомлений анимации в заданных диапазонах кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FindAnimNotifyStateClassesInFrameRanges ``

## `` AnimDatabaseFrameRangesLibrary:FindCurvesInFrameRanges ``

Находит все кривые, присутствующие в заданных диапазонах кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FindCurvesInFrameRanges ``

## `` AnimDatabaseFrameRangesLibrary:FindSyncMarkersInFrameRanges ``

Находит все маркеры синхронизации, присутствующие в указанных диапазонах кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FindSyncMarkersInFrameRanges ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesAll ``

Создать набор диапазонов кадров для всех данных в базе данных. (Это то же самое, что MakeFrameRangesFromDatabase).

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesAll ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesAnimSequenceAssets ``

Получает все ресурсы последовательностей анимации, включённые в заданный набор диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesAnimSequenceAssets ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesAnimSequences ``

Получает все последовательности анимации, включённые в заданный набор диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesAnimSequences ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesAverageFrameNum ``

Возвращает среднее количество кадров в наборе диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesAverageFrameNum ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesBounds ``

Возвращает диапазоны кадров, ограничивающие заданные диапазоны кадров в каждой последовательности

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesBounds ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesBoundsFrames ``

Возвращает диапазоны кадров, ограничивающие заданные кадры в каждой последовательности

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesBoundsFrames ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesContains ``

Проверить, содержит ли набор диапазонов кадров заданную последовательность и кадр

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesContains ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesContainsSequence ``

Проверить, содержит ли набор диапазонов кадров заданную последовательность

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesContainsSequence ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesContainsTime ``

Проверить, содержит ли набор диапазонов кадров заданную последовательность и время

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesContainsTime ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesContentHash ``

Вычисляет хэш, представляющий содержимое набора диапазонов кадров в базе данных. Этот хэш не является надёжным, поэтому не следует полагаться на него в
критически важных целях, но его можно использовать для обнаружения изменений данных, например для отображения предупреждений в интерфейсах.

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesContentHash ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesDifference ``

Возвращает разность одного или нескольких наборов диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesDifference ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesDifferenceFromArray ``

Возвращает разность нескольких диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesDifferenceFromArray ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesEqual ``

Проверить, равны ли два набора диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesEqual ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesFramesDifference ``

Возвращает разность набора диапазонов кадров и набора кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesFramesDifference ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesGatherRanges ``

Возвращает набор диапазонов кадров, содержащий только диапазоны заданных индексов.

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesGatherRanges ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesIntersection ``

Возвращает пересечение одного или нескольких наборов диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesIntersection ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesIntersectionFromArray ``

Возвращает пересечение нескольких диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesIntersectionFromArray ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesIntersects ``

Возвращает все диапазоны кадров из A, которые содержат любую часть диапазонов кадров из B

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesIntersects ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesIntersectsFrames ``

Возвращает все диапазоны кадров из A, которые содержат любую часть кадров из B

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesIntersectsFrames ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesIsEmpty ``

Проверить, пуст ли заданный набор диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesIsEmpty ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesMaxFrameNum ``

Возвращает наибольшее количество кадров в наборе диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesMaxFrameNum ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesMinFrameNum ``

Возвращает наименьшее количество кадров в наборе диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesMinFrameNum ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesNone ``

Создаёт пустой набор диапазонов кадров. (Это то же самое, что MakeEmptyFrameRanges).

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesNone ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesNot ``

Возвращает все диапазоны кадров в данных за вычетом заданного набора диапазонов кадров.

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesNot ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesPad ``

Возвращает набор диапазонов кадров с заданным количеством кадров, добавленных с каждого конца. Объединяет диапазоны, если это приводит к наложениям.

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesPad ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesPadEnd ``

Возвращает набор диапазонов кадров с заданным количеством кадров, добавленных в конец. Объединяет диапазоны, если это приводит к наложениям.

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesPadEnd ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesPadStart ``

Возвращает набор диапазонов кадров с указанным количеством кадров, добавленных в начало. Объединяет диапазоны, если это приводит к наложениям.

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesPadStart ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesRangeAtIndex ``

Возвращает один диапазон кадров из набора диапазонов кадров по заданному индексу

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesRangeAtIndex ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesStatistics ``

Вычисляет различные полезные статистические данные для заданного набора диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesStatistics ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesToString ``

Преобразует объект FrameRanges в строку.

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesToString ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesToStringFormat ``

Полностью преобразует объект FrameRanges в строку.

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesToStringFormat ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesTotalFrameNum ``

Возвращает общее количество кадров в наборе диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesTotalFrameNum ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesTotalRangeNum ``

Возвращает общее количество диапазонов в наборе диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesTotalRangeNum ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesTrim ``

Возвращает набор диапазонов кадров с заданным количеством кадров, обрезанных с каждого конца. Диапазоны короче, чем сумма TrimStartFrames + TrimEndFrames, будут удалены.

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesTrim ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesTrimEnd ``

Возвращает набор диапазонов кадров с заданным количеством кадров, обрезанных с конца. Диапазоны короче TrimFrames будут удалены.

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesTrimEnd ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesTrimStart ``

Возвращает набор диапазонов кадров с заданным количеством кадров, обрезанных с начала. Диапазоны короче TrimFrames будут удалены.

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesTrimStart ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesUnion ``

Возвращает объединение одного или нескольких наборов диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesUnion ``

## `` AnimDatabaseFrameRangesLibrary:FrameRangesUnionFromArray ``

Возвращает объединение нескольких диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FrameRangesUnionFromArray ``

## `` AnimDatabaseFrameRangesLibrary:FramesFrameRangesDifference ``

Возвращает разность набора кадров и набора диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FramesFrameRangesDifference ``

## `` AnimDatabaseFrameRangesLibrary:FramesFrameRangesIntersection ``

Возвращает пересечение набора кадров и набора диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FramesFrameRangesIntersection ``

## `` AnimDatabaseFrameRangesLibrary:FramesFrameRangesUnion ``

Возвращает объединение набора кадров и набора диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:FramesFrameRangesUnion ``

## `` AnimDatabaseFrameRangesLibrary:MakeEmptyFrameRanges ``

Создать пустой набор FrameRanges

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeEmptyFrameRanges ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAfterFrames ``

Создать набор FrameRanges для всех кадров после заданного набора кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAfterFrames ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAnimNotify ``

Создать набор однокадровых FrameRanges из заданного уведомления анимации

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAnimNotify ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAnimNotifyState ``

Создать набор FrameRanges с диапазонами, заданными указанным состоянием уведомления анимации

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAnimNotifyState ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAnimNotifyStateNotActive ``

Создать набор FrameRanges с диапазонами, заданными периодами, когда указанное состояние уведомления анимации неактивно

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAnimNotifyStateNotActive ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAnimNotifyStates ``

Создать несколько наборов FrameRanges с диапазонами, заданными указанными состояниями уведомлений анимации

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAnimNotifyStates ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAnimNotifyStatesIntersection ``

Создать набор FrameRanges с диапазонами, заданными всеми указанными состояниями уведомлений анимации

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAnimNotifyStatesIntersection ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAnimNotifyStatesUnion ``

Создать набор FrameRanges с диапазонами, заданными любым из указанных состояний уведомлений анимации

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAnimNotifyStatesUnion ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAnimSequence ``

Создать набор FrameRanges для заданной последовательности анимации в базе данных

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAnimSequence ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAnimSequences ``

Создать набор FrameRanges для заданной последовательности анимации в базе данных

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAnimSequences ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAssetName ``

Создать набор FrameRanges для всех последовательностей с совпадающим названием ресурса в заданном наборе диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAssetName ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAssetNameContains ``

Создать набор FrameRanges для всех последовательностей, в названиях ресурсов которых содержится указанная строка

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAssetNameContains ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAssetNameContainsOneOf ``

Создать набор FrameRanges для всех последовательностей, в названии ресурса которых содержится любая из заданных строк

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAssetNameContainsOneOf ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAssetNameEndsWith ``

Создать набор FrameRanges для всех последовательностей, в названии ресурса которых заданная строка используется как суффикс

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAssetNameEndsWith ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAssetNameEndsWithOneOf ``

Создать набор FrameRanges для всех последовательностей, названия ресурсов которых оканчиваются любым из заданных суффиксов

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAssetNameEndsWithOneOf ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAssetNameStartsWith ``

Создать набор FrameRanges для всех последовательностей, в названиях ресурсов которых заданная строка используется как префикс

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAssetNameStartsWith ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAssetNameStartsWithOneOf ``

Создать набор FrameRanges для всех последовательностей, названия ресурсов которых начинаются с любого из заданных префиксов

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAssetNameStartsWithOneOf ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAssetPackageContains ``

Создать набор FrameRanges для всех последовательностей, где имя пакета содержит заданную подстроку

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAssetPackageContains ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAssetPackageContainsOneOf ``

Создать набор FrameRanges для всех последовательностей, где имя пакета содержит любую из заданных подстрок

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromAssetPackageContainsOneOf ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromBeforeFrames ``

Создать набор FrameRanges для всех кадров до заданного набора кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromBeforeFrames ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromClass ``

Создать набор FrameRanges с помощью заданного класса UAnimDatabaseFrameRangesFunction

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromClass ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromDatabase ``

Создать набор FrameRanges для всех анимаций в базе данных

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromDatabase ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromForceRootLockDisabled ``

Создать набор FrameRanges только для анимаций с отключённой принудительной блокировкой корневого элемента в наборе диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromForceRootLockDisabled ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromForceRootLockEnabled ``

Создать набор FrameRanges только для анимаций с принудительной блокировкой корневого элемента в наборе диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromForceRootLockEnabled ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromFrames ``

Создать набор однокадровых FrameRanges из заданных кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromFrames ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromFunction ``

Создать набор FrameRanges, используя заданный объект UAnimDatabaseFrameRangesFunction

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromFunction ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromLooped ``

Создать набор FrameRanges только для зацикленных анимаций в наборе диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromLooped ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromMirrored ``

Создать набор FrameRanges только для зеркальных анимаций в наборе диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromMirrored ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromNotLooped ``

Создать набор FrameRanges только для незацикленных анимаций в наборе диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromNotLooped ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromNotMirrored ``

Создать набор FrameRanges только для незеркальных анимаций в заданном наборе диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromNotMirrored ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromRootMotionDisabled ``

Создать набор FrameRanges только для анимаций с отключённым корневым движением в наборе диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromRootMotionDisabled ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromRootMotionEnabled ``

Создать набор FrameRanges только для анимаций с включённым корневым движением в наборе диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromRootMotionEnabled ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromSequenceIndex ``

Создать набор FrameRanges для одной последовательности в базе данных

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromSequenceIndex ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromSequenceRange ``

Создать набор FrameRanges для одного диапазона в последовательности в базе данных

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromSequenceRange ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromSequences ``

Создать набор FrameRanges для всех заданных последовательностей анимации

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromSequences ``

## `` AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromSyncMarker ``

Создать набор однокадровых FrameRanges из заданного маркера синхронизации

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFrameRangesFromSyncMarker ``

## `` AnimDatabaseFrameRangesLibrary:MakeFramesAtFrameRangesEnds ``

Создать набор кадров из всех конечных кадров заданного набора FrameRanges

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFramesAtFrameRangesEnds ``

## `` AnimDatabaseFrameRangesLibrary:MakeFramesAtFrameRangesStarts ``

Создать набор кадров из всех начальных кадров заданного набора FrameRanges

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFramesAtFrameRangesStarts ``

## `` AnimDatabaseFrameRangesLibrary:MakeFramesFromFrameRangesInterval ``

Создать набор кадров из заданного набора FrameRanges, выбирая кадры через равные интервалы

`` /Script/AnimDatabase.AnimDatabaseFrameRangesLibrary:MakeFramesFromFrameRangesInterval ``

## `` AnimDatabaseFramesFunction:MakeFrames ``

Обратный вызов, создающий набор кадров из UAnimDatabase

`` /Script/AnimDatabase.AnimDatabaseFramesFunction:MakeFrames ``

## `` AnimDatabaseFramesLibrary:FramesAfter ``

Создать набор кадров на заданном количестве кадров после другого набора кадров. Будет использовать ShiftBehavior, чтобы определить, следует ли зажимать или отбрасывать кадры, выходящие за пределы допустимого диапазона последовательности.

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:FramesAfter ``

## `` AnimDatabaseFramesLibrary:FramesBefore ``

Создать набор кадров на заданном количестве кадров до другого набора кадров. Будет использовать ShiftBehavior, чтобы определить, следует ли зажимать или отбрасывать кадры, выходящие за пределы допустимого диапазона последовательности.

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:FramesBefore ``

## `` AnimDatabaseFramesLibrary:FramesDifference ``

Вычисляет разность двух наборов кадров

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:FramesDifference ``

## `` AnimDatabaseFramesLibrary:FramesDifferenceFromArray ``

Вычисляет разницу массива объектов кадров

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:FramesDifferenceFromArray ``

## `` AnimDatabaseFramesLibrary:FramesEqual ``

Проверяет равенство двух наборов кадров

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:FramesEqual ``

## `` AnimDatabaseFramesLibrary:FramesIntersection ``

Вычисляет пересечение двух наборов кадров

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:FramesIntersection ``

## `` AnimDatabaseFramesLibrary:FramesIntersectionFromArray ``

Вычисляет пересечение массива объектов Frames

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:FramesIntersectionFromArray ``

## `` AnimDatabaseFramesLibrary:FramesIsEmpty ``

Проверить, пуст ли заданный набор

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:FramesIsEmpty ``

## `` AnimDatabaseFramesLibrary:FramesNone ``

Создаёт пустой набор кадров. (Это то же самое, что MakeEmptyFrames).

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:FramesNone ``

## `` AnimDatabaseFramesLibrary:FramesToString ``

Преобразует объект кадров в строку.

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:FramesToString ``

## `` AnimDatabaseFramesLibrary:FramesToStringFormat ``

Полностью преобразует объект кадров в строку.

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:FramesToStringFormat ``

## `` AnimDatabaseFramesLibrary:FramesUnion ``

Вычисляет объединение двух наборов кадров

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:FramesUnion ``

## `` AnimDatabaseFramesLibrary:FramesUnionFromArray ``

Вычисляет объединение массива объектов кадров

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:FramesUnionFromArray ``

## `` AnimDatabaseFramesLibrary:MakeEmptyFrames ``

Создать пустой набор Frames

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:MakeEmptyFrames ``

## `` AnimDatabaseFramesLibrary:MakeFramesFromAnimNotifiesOnTrack ``

Создать набор кадров по временам всех экземпляров AnimNotifies в базе данных, находящихся на дорожке с заданным именем

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:MakeFramesFromAnimNotifiesOnTrack ``

## `` AnimDatabaseFramesLibrary:MakeFramesFromAnimNotify ``

Создать набор кадров по моментам времени всех экземпляров указанного класса AnimNotify в базе данных

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:MakeFramesFromAnimNotify ``

## `` AnimDatabaseFramesLibrary:MakeFramesFromAnimNotifyStateEnd ``

Создать набор кадров по моментам окончания всех экземпляров указанного класса UAnimNotifyState в базе данных

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:MakeFramesFromAnimNotifyStateEnd ``

## `` AnimDatabaseFramesLibrary:MakeFramesFromAnimNotifyStateStart ``

Создать набор кадров по моментам начала всех экземпляров указанного класса UAnimNotifyState в базе данных

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:MakeFramesFromAnimNotifyStateStart ``

## `` AnimDatabaseFramesLibrary:MakeFramesFromAnimNotifyUnion ``

Создать набор кадров из всех заданных уведомлений анимации

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:MakeFramesFromAnimNotifyUnion ``

## `` AnimDatabaseFramesLibrary:MakeFramesFromClass ``

Создать набор кадров, используя заданный класс

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:MakeFramesFromClass ``

## `` AnimDatabaseFramesLibrary:MakeFramesFromFunction ``

Создать набор кадров с помощью заданной функции

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:MakeFramesFromFunction ``

## `` AnimDatabaseFramesLibrary:MakeFramesFromSequenceAndTime ``

Создать набор кадров, состоящий из одного кадра из последовательности с заданным индексом в базе данных, в заданный момент времени

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:MakeFramesFromSequenceAndTime ``

## `` AnimDatabaseFramesLibrary:MakeFramesFromSyncMarker ``

Создать набор Frames из временных значений, заданных всеми экземплярами указанного SyncMarker в базе данных

`` /Script/AnimDatabase.AnimDatabaseFramesLibrary:MakeFramesFromSyncMarker ``

## `` AnimDatabaseFunction:Run ``

Запустить функцию базы данных для предоставленной базы данных и диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseFunction:Run ``

## `` AnimDatabaseIndex:Build ``

Создаёт индекс, вызывая функцию BuildIndex.

`` /Script/AnimDatabase.AnimDatabaseIndex:Build ``

## `` AnimDatabaseIndexFunction:BuildIndex ``

Создаёт индекс для указанной базы данных и диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseIndexFunction:BuildIndex ``

## `` AnimDatabaseIndexLibrary:FindAttachBoneMatch ``

Находит наиболее подходящую позу для заданного расположения и направления кости прикрепления

`` /Script/AnimDatabase.AnimDatabaseIndexLibrary:FindAttachBoneMatch ``

## `` AnimDatabaseIndexLibrary:FindTransitionPoseMatch ``

Находит наиболее подходящую переходную позу по заданному индексу переходной позы

`` /Script/AnimDatabase.AnimDatabaseIndexLibrary:FindTransitionPoseMatch ``

## `` AnimDatabaseLibrary:AddAnimNotifiesToSequence ``

Добавляет AnimNotify указанного класса в последовательность в указанное время

`` /Script/AnimDatabase.AnimDatabaseLibrary:AddAnimNotifiesToSequence ``

## `` AnimDatabaseLibrary:AddAnimNotifyStatesToSequence ``

Добавляет AnimNotifyStates указанного класса в последовательность в заданное время с заданной продолжительностью

`` /Script/AnimDatabase.AnimDatabaseLibrary:AddAnimNotifyStatesToSequence ``

## `` AnimDatabaseLibrary:DatabaseAddAnimNotifies ``

Создать AnimNotifies в указанных кадрах в базе данных, используя указанные названия дорожек и классы

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseAddAnimNotifies ``

## `` AnimDatabaseLibrary:DatabaseAddAnimNotify ``

Создать AnimNotifies в указанных кадрах в базе данных, используя указанные название дорожки и класс

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseAddAnimNotify ``

## `` AnimDatabaseLibrary:DatabaseAddAnimNotifyObject ``

Создать AnimNotifies в указанных кадрах на основе дубликата заданного AnimNotify

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseAddAnimNotifyObject ``

## `` AnimDatabaseLibrary:DatabaseAddAnimNotifyObjects ``

Создать AnimNotifies в указанных кадрах в базе данных, используя указанные названия дорожек и дубликаты указанных AnimNotifies

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseAddAnimNotifyObjects ``

## `` AnimDatabaseLibrary:DatabaseAddAnimNotifyState ``

Создать AnimNotifyStates в указанных FrameRanges в базе данных, используя указанные имя дорожки и класс

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseAddAnimNotifyState ``

## `` AnimDatabaseLibrary:DatabaseAddAnimNotifyStateObject ``

Создать AnimNotifyStates в указанных FrameRanges из дубликата заданного AnimNotifyState

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseAddAnimNotifyStateObject ``

## `` AnimDatabaseLibrary:DatabaseAddAnimNotifyStateObjects ``

Создать AnimNotifyStates в указанных FrameRanges в базе данных, используя указанные названия дорожек и дубликаты указанных AnimNotifyStates

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseAddAnimNotifyStateObjects ``

## `` AnimDatabaseLibrary:DatabaseAddAnimNotifyStates ``

Создать AnimNotifyStates в указанных FrameRanges в базе данных, используя указанные названия дорожек и классы

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseAddAnimNotifyStates ``

## `` AnimDatabaseLibrary:DatabaseAddCurve ``

Записать указанный атрибут кадра с плавающей запятой обратно в анимации в базе данных с указанным именем кривой

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseAddCurve ``

## `` AnimDatabaseLibrary:DatabaseAddCurves ``

Записать указанные атрибуты кадра с плавающей запятой обратно в анимации в базе данных с указанными именами кривых

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseAddCurves ``

## `` AnimDatabaseLibrary:DatabaseAddSyncMarker ``

Создать SyncMarkers в указанных кадрах в базе данных, используя заданное название дорожки и название маркера синхронизации

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseAddSyncMarker ``

## `` AnimDatabaseLibrary:DatabaseAddSyncMarkers ``

Создать SyncMarkers в указанных кадрах в базе данных, используя заданные названия дорожки и названия маркера синхронизации

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseAddSyncMarkers ``

## `` AnimDatabaseLibrary:DatabaseExportAsAnimSequences ``

Экспортирует указанные диапазоны кадров в базе данных в виде AnimSequence в указанный путь

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseExportAsAnimSequences ``

## `` AnimDatabaseLibrary:DatabaseExportAsBVH ``

Экспортирует заданные диапазоны кадров в базе данных в виде файлов BVH в указанный каталог

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseExportAsBVH ``

## `` AnimDatabaseLibrary:DatabaseExportNotifies ``

Экспортирует все AnimNotifies и AnimNotifyStates в формате JSON

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseExportNotifies ``

## `` AnimDatabaseLibrary:DatabaseExportRootMotion ``

Экспортирует корневое движение заданных диапазонов кадров в базе данных как файл JSON

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseExportRootMotion ``

## `` AnimDatabaseLibrary:DatabaseImportFromBVH ``

Импортирует все файлы BVH из указанного каталога ImportPath в каталог AssetPath и добавляет их в базу данных

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseImportFromBVH ``

## `` AnimDatabaseLibrary:DatabaseImportNotifies ``

Импортирует AnimNotifies и AnimNotifyStates из файла JSON

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseImportNotifies ``

## `` AnimDatabaseLibrary:DatabaseMakeLooped ``

Делает заданные диапазоны циклическими в базе данных

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseMakeLooped ``

## `` AnimDatabaseLibrary:DatabasePatchRanges ``

Корректирует указанные диапазоны для заданных костей с использованием простой интерполяции

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabasePatchRanges ``

## `` AnimDatabaseLibrary:DatabaseRemoveAnimNotifiesFromTrack ``

Удалить все уведомления анимации на заданной дорожке

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseRemoveAnimNotifiesFromTrack ``

## `` AnimDatabaseLibrary:DatabaseRemoveAnimNotifiesFromTracks ``

Удалить все уведомления анимации с заданных дорожек

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseRemoveAnimNotifiesFromTracks ``

## `` AnimDatabaseLibrary:DatabaseRemoveFootGroundPenetration ``

Удаляет проникновение стоп в землю в базе данных

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseRemoveFootGroundPenetration ``

## `` AnimDatabaseLibrary:DatabaseRemoveNotifies ``

Удаляет все AnimNotifies и AnimNotifyStates из указанных диапазонов кадров

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseRemoveNotifies ``

## `` AnimDatabaseLibrary:DatabaseRemoveSyncMarkerFromTrack ``

Удалить все маркеры синхронизации на заданной дорожке

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseRemoveSyncMarkerFromTrack ``

## `` AnimDatabaseLibrary:DatabaseRemoveSyncMarkerFromTracks ``

Удалить все маркеры синхронизации с заданных дорожек

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseRemoveSyncMarkerFromTracks ``

## `` AnimDatabaseLibrary:DatabaseResetBoneTransform ``

Установить локальные преобразования указанной кости в базе данных в исходную позу

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseResetBoneTransform ``

## `` AnimDatabaseLibrary:DatabaseResetBoneTransforms ``

Установить локальные преобразования указанных костей в базе данных для исходной позы

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseResetBoneTransforms ``

## `` AnimDatabaseLibrary:DatabaseSetGlobalBoneTransform ``

Установить глобальное преобразование указанной кости в базе данных в соответствии с указанным атрибутом кадра преобразования

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseSetGlobalBoneTransform ``

## `` AnimDatabaseLibrary:DatabaseSetGlobalBoneTransforms ``

Установить глобальные преобразования указанных костей в базе данных в соответствии с указанными атрибутами кадра преобразования

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseSetGlobalBoneTransforms ``

## `` AnimDatabaseLibrary:DatabaseSetLocalBoneTransform ``

Установить локальное преобразование указанной кости в базе данных в соответствии с указанным атрибутом кадра преобразования

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseSetLocalBoneTransform ``

## `` AnimDatabaseLibrary:DatabaseSetLocalBoneTransforms ``

Установить локальные преобразования указанных костей в базе данных в соответствии с указанными атрибутами кадра преобразования

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseSetLocalBoneTransforms ``

## `` AnimDatabaseLibrary:DatabaseSetToReferencePose ``

Задаёт указанные диапазоны в исходную позу, за исключением IgnoreBoneIndices

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseSetToReferencePose ``

## `` AnimDatabaseLibrary:DatabaseStripUnusedBoneTracks ``

Удаляет неиспользуемые дорожки костей из данных для уменьшения размера файла на диске

`` /Script/AnimDatabase.AnimDatabaseLibrary:DatabaseStripUnusedBoneTracks ``

## `` AnimDatabaseLibrary:EnableRootMotionAndForceRootLockOnSequences ``

Включает корневое движение и принудительную блокировку корня на указанных последовательностях анимации

`` /Script/AnimDatabase.AnimDatabaseLibrary:EnableRootMotionAndForceRootLockOnSequences ``

## `` AnimDatabaseLibrary:GetAnimSequenceAnimNotifyClasses ``

Получает все классы AnimNotify, присутствующие в заданной последовательности AnimSequence

`` /Script/AnimDatabase.AnimDatabaseLibrary:GetAnimSequenceAnimNotifyClasses ``

## `` AnimDatabaseLibrary:GetAnimSequenceAnimNotifyStateClasses ``

Получает все классы AnimNotifyState, присутствующие в заданной последовательности AnimSequence

`` /Script/AnimDatabase.AnimDatabaseLibrary:GetAnimSequenceAnimNotifyStateClasses ``

## `` AnimDatabaseLibrary:GetAnimSequenceAnimNotifyStateTimesAndDurations ``

Получает время и длительность каждого AnimNotifyState заданного класса в заданной последовательности

`` /Script/AnimDatabase.AnimDatabaseLibrary:GetAnimSequenceAnimNotifyStateTimesAndDurations ``

## `` AnimDatabaseLibrary:GetAnimSequenceAnimNotifyTimes ``

Получает время каждого AnimNotify заданного класса в заданной последовательности

`` /Script/AnimDatabase.AnimDatabaseLibrary:GetAnimSequenceAnimNotifyTimes ``

## `` AnimDatabaseLibrary:RemoveAllAnimNotifiesAndAnimNotifyStatesFromSequence ``

Удаляет из последовательности все уведомления об анимации и их состояния

`` /Script/AnimDatabase.AnimDatabaseLibrary:RemoveAllAnimNotifiesAndAnimNotifyStatesFromSequence ``

## `` AnimDatabasePoseStateLibrary:MakePoseState ``

Создать новое пустое состояние позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:MakePoseState ``

## `` AnimDatabasePoseStateLibrary:PoseStateAngleAttributeDegrees ``

Получить указанный атрибут как угол в градусах

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateAngleAttributeDegrees ``

## `` AnimDatabasePoseStateLibrary:PoseStateAngleAttributeRadians ``

Получить указанный атрибут как угол в радианах

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateAngleAttributeRadians ``

## `` AnimDatabasePoseStateLibrary:PoseStateAngularVelocityAttribute ``

Получить указанный атрибут как угловую скорость

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateAngularVelocityAttribute ``

## `` AnimDatabasePoseStateLibrary:PoseStateAttributeName ``

Получить информацию о том, находится ли заданное имя атрибута в состоянии позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateAttributeName ``

## `` AnimDatabasePoseStateLibrary:PoseStateAttributeNum ``

Получить количество атрибутов в состоянии позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateAttributeNum ``

## `` AnimDatabasePoseStateLibrary:PoseStateAttributeString ``

Получает строковое представление заданного атрибута в состоянии позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateAttributeString ``

## `` AnimDatabasePoseStateLibrary:PoseStateAttributeType ``

Получить информацию о том, находится ли указанный тип атрибута в состоянии позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateAttributeType ``

## `` AnimDatabasePoseStateLibrary:PoseStateBoneWorldLinearVelocity ``

Получить линейную скорость в пространстве мира для заданной кости в состоянии позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateBoneWorldLinearVelocity ``

## `` AnimDatabasePoseStateLibrary:PoseStateBoneWorldLocation ``

Получить положение в пространстве мира для указанной кости в состоянии позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateBoneWorldLocation ``

## `` AnimDatabasePoseStateLibrary:PoseStateBoneWorldRotation ``

Получить вращение в мировом пространстве для указанной кости в состоянии позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateBoneWorldRotation ``

## `` AnimDatabasePoseStateLibrary:PoseStateBoneWorldTransform ``

Получить преобразование указанной кости в пространстве мира в состоянии позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateBoneWorldTransform ``

## `` AnimDatabasePoseStateLibrary:PoseStateBoolAttribute ``

Получить указанный атрибут как логическое значение

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateBoolAttribute ``

## `` AnimDatabasePoseStateLibrary:PoseStateCopy ``

Копировать состояние позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateCopy ``

## `` AnimDatabasePoseStateLibrary:PoseStateDirectionAttribute ``

Получить указанный атрибут как направление

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateDirectionAttribute ``

## `` AnimDatabasePoseStateLibrary:PoseStateEventAttribute ``

Получить указанный атрибут как событие

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateEventAttribute ``

## `` AnimDatabasePoseStateLibrary:PoseStateFloatAttribute ``

Получить указанный атрибут как значение с плавающей запятой

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateFloatAttribute ``

## `` AnimDatabasePoseStateLibrary:PoseStateIsAttributeActive ``

Узнать, активен ли указанный атрибут в состоянии позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateIsAttributeActive ``

## `` AnimDatabasePoseStateLibrary:PoseStateLinearVelocityAttribute ``

Получить указанный атрибут как линейную скорость

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateLinearVelocityAttribute ``

## `` AnimDatabasePoseStateLibrary:PoseStateLocationAttribute ``

Получить указанный атрибут как расположение

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateLocationAttribute ``

## `` AnimDatabasePoseStateLibrary:PoseStateRootAngularVelocity ``

Получить корневую угловую скорость состояния позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateRootAngularVelocity ``

## `` AnimDatabasePoseStateLibrary:PoseStateRootDirection ``

Получить корневое направление состояния позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateRootDirection ``

## `` AnimDatabasePoseStateLibrary:PoseStateRootLinearVelocity ``

Получить корневую линейную скорость состояния позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateRootLinearVelocity ``

## `` AnimDatabasePoseStateLibrary:PoseStateRootLocation ``

Получить корневое расположение состояния позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateRootLocation ``

## `` AnimDatabasePoseStateLibrary:PoseStateRootLocationAndRotation ``

Получить корневое расположение и вращение состояния позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateRootLocationAndRotation ``

## `` AnimDatabasePoseStateLibrary:PoseStateRootRotation ``

Получить корневое вращение состояния позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateRootRotation ``

## `` AnimDatabasePoseStateLibrary:PoseStateRootScalarVelocity ``

Получить корневую скалярную скорость состояния позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateRootScalarVelocity ``

## `` AnimDatabasePoseStateLibrary:PoseStateRootScale3D ``

Получить масштаб корня состояния позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateRootScale3D ``

## `` AnimDatabasePoseStateLibrary:PoseStateRootTransform ``

Получить корневое преобразование состояния позы

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateRootTransform ``

## `` AnimDatabasePoseStateLibrary:PoseStateRotationAttribute ``

Получить указанный атрибут как вращение

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateRotationAttribute ``

## `` AnimDatabasePoseStateLibrary:PoseStateScalarVelocityAttribute ``

Получить указанный атрибут как скалярную скорость

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateScalarVelocityAttribute ``

## `` AnimDatabasePoseStateLibrary:PoseStateScaleAttribute ``

Получить указанный атрибут как масштаб

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateScaleAttribute ``

## `` AnimDatabasePoseStateLibrary:PoseStateTransformAttribute ``

Получить указанный атрибут как преобразование

`` /Script/AnimDatabase.AnimDatabasePoseStateLibrary:PoseStateTransformAttribute ``

## `` AnimDatabaseQuery:ForceRefresh ``

Принудительно обновляет объект запроса

`` /Script/AnimDatabase.AnimDatabaseQuery:ForceRefresh ``

## `` AnimDatabaseQuery:RunFunction ``

Оценить указанную функцию в базе данных в выбранными диапазонами

`` /Script/AnimDatabase.AnimDatabaseQuery:RunFunction ``

