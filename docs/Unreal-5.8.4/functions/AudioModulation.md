# AudioModulation

[Все модули](README.md)

## `` AudioModulationDestination:ClearModulator ``

Возвращает значение true, если модулятор был установлен и очищен.

`` /Script/AudioModulation.AudioModulationDestination:ClearModulator ``

## `` AudioModulationDestination:GetModulator ``

Возвращает текущий заданный модулятор.

`` /Script/AudioModulation.AudioModulationDestination:GetModulator ``

## `` AudioModulationDestination:GetValue ``

Возвращает последнее рассчитанное значение модулятора, полученное из потока обработки элементов управления.

`` /Script/AudioModulation.AudioModulationDestination:GetValue ``

## `` AudioModulationDestination:SetModulator ``

Возвращает значение true, если для модулятора было задано новое значение или он уже имел указанное значение.

`` /Script/AudioModulation.AudioModulationDestination:SetModulator ``

## `` AudioModulationStatics:ActivateBusMix ``

Вручную активирует микс модуляции шины. При вызове деактивация происходит только при
ручной деактивации микса, удалении ссылки на него или его разрушении (т. е. деактивация не выполняется,
если все ссылки стали неактивными).
@param BusMix — Активируемый микс

`` /Script/AudioModulation.AudioModulationStatics:ActivateBusMix ``

## `` AudioModulationStatics:ClearAllGlobalBusMixValues ``

Удаляет все значения микса глобальной шины управления, если таковые установлены, используя применяемое время затухания для возврата всех значений к значению параметра по умолчанию их соответствующей шины.
@param FadeTime — Время затухания при интерполяции между текущим значением и новыми значениями.
                                     Если значение не является положительным, изменение наступает немедленно.

`` /Script/AudioModulation.AudioModulationStatics:ClearAllGlobalBusMixValues ``

## `` AudioModulationStatics:ClearGlobalBusMixValue ``

Удаляет микс глобальной шины управления, если таковой установлен, используя применяемое время затухания для возврата к значению параметра по умолчанию предоставленной шины.
@param Bus — Шина, связанная с миксом для обновления
@param FadeTime — Время затухания при интерполяции между текущим значением и новыми значениями.
                                     Если значение не является положительным, изменение наступает немедленно.

`` /Script/AudioModulation.AudioModulationStatics:ClearGlobalBusMixValue ``

## `` AudioModulationStatics:CreateADEnvelopeGenerator ``

Создаёт генератор модуляции на основе огибающей нарастания/затухания.
@param Name — название генератора.
@param Params - настройки огибающей нарастания / затухания.
@return Команда записи параметра в переменную схемы, чтобы он не был удалён сборщиком мусора.

`` /Script/AudioModulation.AudioModulationStatics:CreateADEnvelopeGenerator ``

## `` AudioModulationStatics:CreateBus ``

Создаёт шину модуляции с заданным значением по умолчанию.
@param Name — название шины
@param Parameter — значение по умолчанию для создаваемой шины
@param Activate — (УСТАРЕЛО в версии 5.4: используйте UAudioModulationDestination) активировать шину
при создании или нет. Если true, деактивация происходит только при ручной деактивации возвращённой шины, удалении ссылки на неё
или её уничтожении (т. е. не деактивируется, если все ссылки стали неактивными).
@return Возвращает созданную ControlBus.  Её следует сохранить (например, как переменную в схеме), чтобы она не была удалена сборщиком мусора.

`` /Script/AudioModulation.AudioModulationStatics:CreateBus ``

## `` AudioModulationStatics:CreateBusMix ``

Создаёт микс шины управления с заданной конфигурацией этапа.
@param Name — название микса.
@param Stages — этапы, за которые отвечает микс.
@param Activate — активировать микс при создании или нет. Если true, деактивация происходит только при
ручной деактивации возвращённого микса, удалении ссылки на него или его уничтожении (т. е. не деактивируется,
если все ссылки стали неактивными). Он также будет деактивироваться в соответствии со значением параметра Duration.
@param Duration — время, в течение которого микс останется активным до его деактивации.
                                     При значении меньше 0 микс будет оставаться активным, пока его не деактивируют вручную.
@param bRetriggerOnActivation — если установлено значение true и микс уже активен,
                                                               его этапы сначала сбросятся к значениям по умолчанию, а затем снова активируются.
@return Команда записи параметра в переменную схемы, чтобы он не был удалён сборщиком мусора.

`` /Script/AudioModulation.AudioModulationStatics:CreateBusMix ``

## `` AudioModulationStatics:CreateBusMixFromValue ``

Создать микс с уровнями, созданными для каждой предоставленной шины и инициализированными с использованием указанного значения и параметров синхронизации.
@param Buses — шины, к которым прикрепляются этапы нового микса
@param Value — начальное значение для всех этапов, созданных в новом миксе.
@param AttackTime — время нарастания громкости для пользователя при активации микса.
@param ReleaseTime — время затухания для пользователя при отключении микса.

`` /Script/AudioModulation.AudioModulationStatics:CreateBusMixFromValue ``

## `` AudioModulationStatics:CreateBusMixStage ``

Создаёт сцену для микширования шины управления.
@param Bus — сцена шины, к которой применяется значение микса.
@param Value — целевое значение для добавленной сцены шины при активном миксе.
@param AttackTime — время в секундах для постепенного включения сцены.
@param ReleaseTime — время в секундах для постепенного выключения сцены.

`` /Script/AudioModulation.AudioModulationStatics:CreateBusMixStage ``

## `` AudioModulationStatics:CreateEnvelopeFollowerGenerator ``

Создаёт генератор модуляции на основе детектора огибающей с указанными параметрами.
@param Name — название генератора.
@param Params — настройки детектора огибающей, в том числе задающие отслеживаемые данные.
@return Команда записи параметра в переменную схемы, чтобы он не был удалён сборщиком мусора.

`` /Script/AudioModulation.AudioModulationStatics:CreateEnvelopeFollowerGenerator ``

## `` AudioModulationStatics:CreateLFOGenerator ``

Создаёт генератор модуляции на основе низкочастотного модулятора с указанными параметрами.
@param Name — название генератора.
@param Params — настройки низкочастотного модулятора.
@return Команда записи параметра в переменную схемы, чтобы он не был удалён сборщиком мусора.

`` /Script/AudioModulation.AudioModulationStatics:CreateLFOGenerator ``

## `` AudioModulationStatics:CreateModulationDestination ``

Создаёт место назначения модуляции, которое активирует указанный модулятор (если он ещё не активен)
и позволяет извлечь последнее вычисленное значение заданного модулятора в потоке
обработки модуляции.

`` /Script/AudioModulation.AudioModulationStatics:CreateModulationDestination ``

## `` AudioModulationStatics:CreateModulationParameter ``

Создаёт параметр модуляции заданного класса.
@param Name — Название параметра.
@param ParamClass — Тип параметра модуляции для создания.
@param DefaultValue — Нормализованное значение параметра по умолчанию (диапазон 0–1).
@return Команда записи параметра в переменную схемы, чтобы он не было удалён сборщиком мусора.

`` /Script/AudioModulation.AudioModulationStatics:CreateModulationParameter ``

## `` AudioModulationStatics:DeactivateAllBusMixes ``

Отключает все активные миксы шины управления. Сюда относятся глобальные миксы шины управления.

`` /Script/AudioModulation.AudioModulationStatics:DeactivateAllBusMixes ``

## `` AudioModulationStatics:DeactivateBusMix ``

Отключает микс шины модуляции. Не делает ничего, если экземпляр предоставленного микса шины уже не активен.
@param Mix — дективируемый микс

`` /Script/AudioModulation.AudioModulationStatics:DeactivateBusMix ``

## `` AudioModulationStatics:GetModulatorValue ``

Возвращает (нормализованное) значение данного модулятора.
@return Value — Текущее значение модулятора. Если модулятор неактивен, возвращает значение 1,0.

`` /Script/AudioModulation.AudioModulationStatics:GetModulatorValue ``

## `` AudioModulationStatics:GetModulatorsFromDestination ``

Получает список модуляторов, применённых в настоящий момент к точке назначения модуляции.
@param Destination Точка назначения модуляции.
@return Modulators Набор модуляторов.

`` /Script/AudioModulation.AudioModulationStatics:GetModulatorsFromDestination ``

## `` AudioModulationStatics:IsControlBusMixActive ``

Возвращает состояние — активен или нет в данный момент микс шины управления.
@param Mix - Проверяемый микс шины управления.
@return Активен или нет в данный момент микс шины.

`` /Script/AudioModulation.AudioModulationStatics:IsControlBusMixActive ``

## `` AudioModulationStatics:LoadMixFromProfile ``

Загружает микс шины управления из профиля в определение микса UObject, десериализованное из файла ini.
@param Mix — объект микса для десериализации профиля из файла .ini .
@param bActivate — Если установлено значение true, активировать микс при загрузке из профиля.
@param ProfileIndex — Индекс профиля, позволяющий загрузить несколько профилей в одиночный объект микса. Если <= 0, выполняется загрузка из профиля по умолчанию (без суффикса).
@return Stages — Значения этапов, загруженные из профиля (пустое значение, если профиль не существует либо не содержит сериализованных значений).

`` /Script/AudioModulation.AudioModulationStatics:LoadMixFromProfile ``

## `` AudioModulationStatics:SaveMixToProfile ``

Сохраняет микс шины управления в профиле, сериализованном в файле ini.  Если микс загружен, использует состояние текущего прокси.
Если не загружен, использует представление UObject по умолчанию.
@param Mix — объект микса для сериализации в профиль .ini.
@param ProfileIndex — Индекс профиля, позволяющий сохранить несколько профилей в одиночный объект микса. Если равен 0, сохранение выполняется в профиль ini по умолчанию (без суффикса).

`` /Script/AudioModulation.AudioModulationStatics:SaveMixToProfile ``

## `` AudioModulationStatics:SetGlobalBusMixValue ``

Задаёт глобальный микс шины управления с одним этапом, связанным с предоставленной шиной, на заданное значение с плавающей запятой.  Этот вызов следует
использовать только для шин, которые должны быть всегда активны. *НЕ* рекомендуется использовать для временных шин, поскольку без вызова функции очистки шины могут
оставаться активными бесконечно.
@param Bus — Шина, связанная с миксом, который требуется обновить
@param Value — Устанавливаемое значение для глобального этапа.
@param FadeTime — Время затухания для пользователя при интерполяции между текущим и новым значением. Если значение отрицательное, происходит откат к последнему установленному
времени затухания на этапе. Если время затухания никогда не задавалось на этапе, по умолчанию оно равно 100 мс.

`` /Script/AudioModulation.AudioModulationStatics:SetGlobalBusMixValue ``

## `` AudioModulationStatics:UpdateMix ``

Устанавливает микс шины управления с предоставленными данными
этапа, если этапы предоставлены в прокси активного экземпляра микса.
Не обновляет определение UObject микса.
@param Mix — Обновляемый микс
@param Stages — Устанавливаемые этапы.  Если микс не ссылается на шину этапа, запрос на обновление этапа игнорируется.
@param FadeTime — Время затухания для пользователя при интерполяции между текущим значением и новыми значениями.
                                     Если значение отрицательное, происходит откат к последнему установленному времени затухания на этапе. Если время затухания для этапа не установлено,
                                     использует время нарастания громкости, установленное для этапа в ресурсе микса.
@param Duration — длительность активации микса. После заданного времени активности
                                     микс автоматически деактивируется. Если значение меньше 0, длительность считается бесконечной
                                     (т. е. микс останется активным до ручной деактивации).
@param bRetriggerOnActivation — если установлено значение true и микс уже активен,
                                                              его этапы сначала сбросятся к значениям по умолчанию, а затем снова активируются.

`` /Script/AudioModulation.AudioModulationStatics:UpdateMix ``

## `` AudioModulationStatics:UpdateMixByFilter ``

Задаёт отфильтрованные сцены заданного класса на указанное целевое значение для активного экземпляра микса.
Не обновляет определение UObject для микса.
@param Mix — изменяемый микс
@param AddressFilter — фильтр адресов, применяемый к указанным сценам микса (опционально).
@param ParamClassFilter — фильтрует шины по классу параметров (опционально).
@param ParamFilter — фильтрует шины по параметру (опционально).
@param Value — целевое значение для микширования отфильтрованных сцен.
@param FadeTime — если значение неотрицательное, обновляет время затухания для полученных сцен шины, подходящих под заданный фильтр.

`` /Script/AudioModulation.AudioModulationStatics:UpdateMixByFilter ``

## `` AudioModulationStatics:UpdateMixFromObject ``

Фиксирует обновления от определения UObject микса шины для активного экземпляра в аудиопотоке
(игнорируется, если микс не активирован).
@param Mix — Обновляемый микс
@param FadeTime — Время затухания для пользователя при интерполяции между текущим значением и новыми значениями.
                                     Если значение отрицательное, происходит откат к последнему установленному времени затухания на этапе. Если время затухания для этапа не установлено,
                                     использует время атаки, установленное для этапа в ресурсе микса.

`` /Script/AudioModulation.AudioModulationStatics:UpdateMixFromObject ``

## `` AudioModulationStatics:UpdateModulator ``

Фиксирует обновления от определения UObject модулятора (например, шина, микс шины, генератор)
для активного экземпляра в аудиопотоке (игнорируется, если тип модулятора не активирован).
@param Modulator — Обновляемый модулятор

`` /Script/AudioModulation.AudioModulationStatics:UpdateModulator ``

## `` SoundControlBusMix:ActivateMix ``

Активирует этот микс во всех активных мирах.

`` /Script/AudioModulation.SoundControlBusMix:ActivateMix ``

## `` SoundControlBusMix:DeactivateAllMixes ``

Деактивирует все миксы во всех активных мирах

`` /Script/AudioModulation.SoundControlBusMix:DeactivateAllMixes ``

## `` SoundControlBusMix:DeactivateMix ``

Деактивирует этот микс во всех активных мирах. Микс полностью деактивируется после завершения времени затухания всех этапов.

`` /Script/AudioModulation.SoundControlBusMix:DeactivateMix ``

## `` SoundControlBusMix:LoadMixFromProfile ``

Загружает микс из предоставленного индекса профиля

`` /Script/AudioModulation.SoundControlBusMix:LoadMixFromProfile ``

## `` SoundControlBusMix:SaveMixToProfile ``

Сохраняет микс в предоставленный индекс профиля

`` /Script/AudioModulation.SoundControlBusMix:SaveMixToProfile ``

## `` SoundControlBusMix:SoloMix ``

Устанавливает соло-режим для этого микса, отключая все остальные и активируя этот
(если не активирован ранее), выполняя при этом тестирование в редакторе для
всех активных миров

`` /Script/AudioModulation.SoundControlBusMix:SoloMix ``

