# ChaosCaching

[Все модули](README.md)

## `` ChaosCacheManager:ClearObservedComponents ``

Очистить все наблюдаемые компоненты

Результат — `` void ``.

Категория — Caching.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bDestroyComponents `` | `` bool `` | — | `` true `` |

`` /Script/ChaosCaching.ChaosCacheManager:ClearObservedComponents ``

## `` ChaosCacheManager:EnablePlayback ``

Включить воспроизведение конкретного компонента с использованием его индекса в списке наблюдаемых компонентов

Результат — `` void ``.

Категория — Caching.

Флаги — Final, RequiredAPI, Native, Protected, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | — | — |
| `` bEnable `` | `` bool `` | — | — |

`` /Script/ChaosCaching.ChaosCacheManager:EnablePlayback ``

## `` ChaosCacheManager:EnablePlaybackByCache ``

Включить воспроизведение конкретного компонента с использованием его названия кэша

Результат — `` void ``.

Категория — Caching.

Флаги — Final, RequiredAPI, Native, Protected, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCacheName `` | `` FName `` | — | — |
| `` bEnable `` | `` bool `` | — | — |

`` /Script/ChaosCaching.ChaosCacheManager:EnablePlaybackByCache ``

## `` ChaosCacheManager:FindOrAddObservedComponent ``

Поиск или добавление компонента примитива в диспетчер кэша

Результат — `` void ``.

Категория — Caching.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InComponent `` | `` UPrimitiveComponent* `` | — | — |
| `` CacheName `` | `` FName `` | out, reference, const | — |
| `` bTransferSimulationFlag `` | `` bool `` | const | `` false `` |

`` /Script/ChaosCaching.ChaosCacheManager:FindOrAddObservedComponent ``

## `` ChaosCacheManager:IsRecording ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Caching.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ChaosCaching.ChaosCacheManager:IsRecording ``

## `` ChaosCacheManager:RemoveObservedComponent ``

Удалить компонента примитива из диспетчера кэша

Результат — `` void ``.

Категория — Caching.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InComponent `` | `` UPrimitiveComponent* `` | — | — |

`` /Script/ChaosCaching.ChaosCacheManager:RemoveObservedComponent ``

## `` ChaosCacheManager:ResetAllComponentTransforms ``

Возвращает для всех компонентов преобразование в пространстве мира, которое они имели на момент первоначальной записи их кэша,
если таковой имеется

Результат — `` void ``.

Категория — Caching.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ChaosCaching.ChaosCacheManager:ResetAllComponentTransforms ``

## `` ChaosCacheManager:ResetSingleTransform ``

Возвращает компонент, находящийся по указанному индексу в списке наблюдаемых, в то состояние преобразования в пространство мира,
в котором он находился на момент первоначальной записи его кэша, если таковой имеется
@param InIndex Индекс компонента, возвращаемого в указанное состояние

Результат — `` void ``.

Категория — Caching.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InIndex `` | `` int32 `` | — | — |

`` /Script/ChaosCaching.ChaosCacheManager:ResetSingleTransform ``

## `` ChaosCacheManager:SetCacheCollection ``

изменить коллекцию кэша для этого проигрывателя
если кэш осуществляет воспроизведение или запись, это не окажет никакого влияния

Результат — `` void ``.

Категория — Caching.

Флаги — Final, RequiredAPI, Native, Protected, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCacheCollection `` | `` UChaosCacheCollection* `` | — | — |

`` /Script/ChaosCaching.ChaosCacheManager:SetCacheCollection ``

## `` ChaosCacheManager:SetCurrentTime ``

Используется для установки времени запуска кэширования из схемы
Обратите внимание, что этот параметр будет проигнорирован при вычислении в режиме игры (в этом случае обязательно используйте вместо этого Start(time) — это позволит правильно остановить вычисление физического потока и перезапустить его после установки времени)

Результат — `` void ``.

Категория — Caching.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CurrentTime `` | `` float `` | — | — |

`` /Script/ChaosCaching.ChaosCacheManager:SetCurrentTime ``

## `` ChaosCacheManager:SetStartTime ``

Предоставить свойство StartTime для Sequencer. GetStartTime будет вызываться по нажатию клавиш.
Обратите внимание, что этот параметр будет проигнорирован при вычислении в режиме игры (в этом случае обязательно используйте вместо этого Start(time) — это позволит правильно остановить вычисление физического потока и перезапустить его после установки времени)

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStartTime `` | `` float `` | — | — |

`` /Script/ChaosCaching.ChaosCacheManager:SetStartTime ``

## `` ChaosCacheManager:Start ``

Запустить расчёт эффективности кэша в указанное время
Если эффективность кэша уже рассчитана, прервать эту операцию, задать время, затем перезапустить операцию
подходит только в случае, если кэш в статичной позе или в игровом режиме

Результат — `` void ``.

Категория — Caching.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStartTime `` | `` float `` | — | `` 0.000000 `` |

`` /Script/ChaosCaching.ChaosCacheManager:Start ``

## `` ChaosCacheManager:Stop ``

прекратить оценку эффективности кэша

Результат — `` void ``.

Категория — Caching.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ChaosCaching.ChaosCacheManager:Stop ``

## `` ChaosCacheManager:TriggerAll ``

Запускает запись или воспроизведение всех наблюдаемых компонентов

Результат — `` void ``.

Категория — Caching.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ChaosCaching.ChaosCacheManager:TriggerAll ``

## `` ChaosCacheManager:TriggerComponent ``

Запускает воспроизведение или запись в компоненте.
Если диспетчер кэша имеет запись наблюдаемого компонента для InComponent и эта запись является запускаемой,
то начинается воспроизведение или запись для этого компонента, в противном случае никаких действий не производится.
@param InComponent Компонент для запуска

Результат — `` void ``.

Категория — Caching.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InComponent `` | `` UPrimitiveComponent* `` | — | — |

`` /Script/ChaosCaching.ChaosCacheManager:TriggerComponent ``

## `` ChaosCacheManager:TriggerComponentByCache ``

Запускает воспроизведение или запись на компоненте.
Ищет запись в списке наблюдаемых компонентов, совпадающую с InCacheName, и запускает
воспроизведение или запись связанного наблюдаемого компонента
@param InCacheName Имя кэша для запуска

Результат — `` void ``.

Категория — Caching.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCacheName `` | `` FName `` | — | — |

`` /Script/ChaosCaching.ChaosCacheManager:TriggerComponentByCache ``

