# GameplayAbilities

[Все модули](README.md)

## `` AbilityAsync:EndAction ``

Явно завершает действие, отключает все обратные вызовы и позволяет уничтожить действие

`` /Script/GameplayAbilities.AbilityAsync:EndAction ``

## `` AbilityAsync_WaitAttributeChanged:WaitForAttributeChanged ``

Дождаться, пока указанный атрибут игрового процесса не изменится в целевом компоненте системы способностей
Функция продолжает прослушивание, пока OnlyTriggerOnce = false
Если используется в графе способностей, это асинхронное действие будет ждать даже после завершения активации. Вместо этой функции рекомендуется использовать WaitForAttributeChange.

`` /Script/GameplayAbilities.AbilityAsync_WaitAttributeChanged:WaitForAttributeChanged ``

## `` AbilityAsync_WaitGameplayEffectApplied:WaitGameplayEffectAppliedToActor ``

Дождитесь применения эффекта игрового процесса к целевому актору.

@param TargetActor Актор, за которым нужно следить, применен или нет к нему эффект игрового процесса
@param SourceFilter Фильтр акторов, который ищет исходный актор, применяющий данный эффект, который нужно передать для запуска этой задачи
@param SourceTagRequirements Требования к тегу игрового процесса для исходного актора, который применяет этот эффект
@param TargetTagRequirements Требования к тегу игрового процесса для целевого актора, к которому применяется этот эффект (в данном случая — он сам)
@param AssetTagRequirements Требования к тегам ресурсов применённого эффекта: "Теги, принадлежащие этому эффекту" в классе эффекта игрового процесса
@param GrantedTagRequirements Требования к тегам, предоставляемым применяемым эффектом: "Предоставить теги целевому актору" в классе эффекта игрового процесса
@param TriggerOnce Если TriggerOnce имеет значение true, эта задача возвращает результат только один раз. В противном случае функция возвращает результат каждый раз, когда применяется отвечающий требованиям эффект в течение всего срока действия способности
@param OptionalExternalOwner Для выполнения этой задачи на другом объекте (не владельце способности) можно дополнительно использовать внешнего владельца. По умолчанию этот параметр можно оставить пустым.
@param ListenForPeriodicEffects Запускать или нет применяемый эффект через определённое количество тактов

`` /Script/GameplayAbilities.AbilityAsync_WaitGameplayEffectApplied:WaitGameplayEffectAppliedToActor ``

## `` AbilityAsync_WaitGameplayEvent:WaitGameplayEventToActor ``

Дождаться, пока указанное событие тега игрового процесса не сработает в целевом компоненте системы способностей
Функция продолжит прослушивание, пока OnlyTriggerOnce = false
Если OnlyMatchExact = false, то срабатывание будет происходить для вложенных тегов
Если используется в графе способностей, это асинхронное действие будет ждать даже после завершения активации. Вместо этой функции рекомендуется использовать WaitGameplayEvent.

`` /Script/GameplayAbilities.AbilityAsync_WaitGameplayEvent:WaitGameplayEventToActor ``

## `` AbilityAsync_WaitGameplayTagAdded:WaitGameplayTagAddToActor ``

Дождаться, пока указанный тег игрового процесса не будет добавлен к компоненту способности целевого актора
Если в момент запуска этой задачи тег уже присутствует, она немедленно транслирует событие "Добавлено". Функция продолжает прослушивание, пока OnlyTriggerOnce = false.
Если используется в графе способностей, это асинхронное действие будет ждать даже после завершения активации. Вместо этой функции рекомендуется использовать WaitGameplayTagAdd.

`` /Script/GameplayAbilities.AbilityAsync_WaitGameplayTagAdded:WaitGameplayTagAddToActor ``

## `` AbilityAsync_WaitGameplayTagCountChanged:WaitGameplayTagCountChangedOnActor ``

Подождать, пока указанное количество тегов игрового процесса не изменится в компоненте способностей целевого актора.
Если оно используется в графе способностей, это асинхронное действие будет ожидать даже после завершения активации. Вместо этого рекомендуется использовать WaitGameplayTagCountChange.

`` /Script/GameplayAbilities.AbilityAsync_WaitGameplayTagCountChanged:WaitGameplayTagCountChangedOnActor ``

## `` AbilityAsync_WaitGameplayTagQuery:WaitGameplayTagQueryOnActor ``

Дождаться момента, когда заданный запрос игрового тега примет значение true или false, в зависимости от TriggerCondition, с учётом ASC целевых акторов.
Если в момент запуска этой задачи тег уже удовлетворяет условию TriggerCondition, она немедленно транслирует событие
"Активировано". Функция продолжает отслеживание до тех пор, пока bOnlyTriggerOnce = false.
При использовании в графе способностей это асинхронное действие будет ждать даже после завершения активации. Вместо этой функции рекомендуется использовать WaitGameplayTagQuery.

`` /Script/GameplayAbilities.AbilityAsync_WaitGameplayTagQuery:WaitGameplayTagQueryOnActor ``

## `` AbilityAsync_WaitGameplayTagRemoved:WaitGameplayTagRemoveFromActor ``

Дождаться, пока указанный тег игрового процесса не будет удалён из компонента способности целевого актора.
Если в момент запуска этой задачи тег отсутствует, она немедленно транслирует событие "Удалено". Функция продолжает прослушивание, пока OnlyTriggerOnce = false.
Если используется в графе способностей, это асинхронное действие будет ждать даже после завершения активации. Вместо этой функции рекомендуется использовать WaitGameplayTagRemove.

`` /Script/GameplayAbilities.AbilityAsync_WaitGameplayTagRemoved:WaitGameplayTagRemoveFromActor ``

## `` AbilitySystemBlueprintLibrary:AbilityTargetDataFromActor ``

Создаёт данные цели одиночного актора

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:AbilityTargetDataFromActor ``

## `` AbilitySystemBlueprintLibrary:AbilityTargetDataFromActorArray ``

Создаёт целевые данные массива акторов

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:AbilityTargetDataFromActorArray ``

## `` AbilitySystemBlueprintLibrary:AbilityTargetDataFromHitResult ``

Создаёт данные цели с одиночным результатом попадания

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:AbilityTargetDataFromHitResult ``

## `` AbilitySystemBlueprintLibrary:AbilityTargetDataFromLocations ``

Создаёт данные цели с местоположением источника и точки попадания

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:AbilityTargetDataFromLocations ``

## `` AbilitySystemBlueprintLibrary:AddAssetTag ``

Добавляет NewGameplayTag к этому экземпляру эффекта

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:AddAssetTag ``

## `` AbilitySystemBlueprintLibrary:AddAssetTags ``

Добавляет NewGameplayTags к этому экземпляру эффекта

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:AddAssetTags ``

## `` AbilitySystemBlueprintLibrary:AddGameplayTags ``

Вручную добавляет набор тегов к указанному актору

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:AddGameplayTags ``

## `` AbilitySystemBlueprintLibrary:AddGrantedTag ``

Этот экземпляр эффекта теперь будет предоставлять NewGameplayTag объекту, к которому применяется этот эффект

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:AddGrantedTag ``

## `` AbilitySystemBlueprintLibrary:AddGrantedTags ``

Этот экземпляр эффекта будет предоставлять NewGameplayTags объекту, к которому применяется этот эффект

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:AddGrantedTags ``

## `` AbilitySystemBlueprintLibrary:AddLooseGameplayTags ``

Вручную добавляет набор тегов к указанному актору и, при необходимости, копирует их.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:AddLooseGameplayTags ``

## `` AbilitySystemBlueprintLibrary:AppendTargetDataHandle ``

Копирует цели из HandleToAdd в TargetHandle

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:AppendTargetDataHandle ``

## `` AbilitySystemBlueprintLibrary:AssignSetByCallerMagnitude ``

Задаёт значение величины задаваемого по вызывающему необработанного названия (обычно нужно использовать версию тега)

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:AssignSetByCallerMagnitude ``

## `` AbilitySystemBlueprintLibrary:AssignTagSetByCallerMagnitude ``

Устанавливает тег игрового процесса, заданный по значению величины вызывающего

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:AssignTagSetByCallerMagnitude ``

## `` AbilitySystemBlueprintLibrary:BindEventWrapperToAnyOfGameplayTagContainerChanged ``

Выполняет привязку в указанном TagContainer для указанных тегов, принадлежащих ASC.
Кэшировать возвращённый дескриптор и вызвать одну из функций \'Unbind\'…\'EventWrapper\', а затем пропустить дескриптор после завершения привязки.
@param TagContainer                      FGameplayTagContainer тегов для отслеживания по ним изменений
@param BindingObject                     UObject, которому принадлежит событие (обычно это он сам)
@param GameplayTagChangedEventWrapperDelegate Событие изменения тегов для активации
@param bExecuteImmediatelyIfTagApplied   Если установлено значение true, привязанное событие будет немедленно запущено, если у нас уже есть этот тег.
@param TagListeningPolicy                Будем ли мы следить за любым изменением тегов или только за тем, которое применено/удалено.
@return                                  FGameplayTagChangedEventWrapperSpecHandle Дескриптор, на основании которого этот запрос на привязку может остаться без привязки.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:BindEventWrapperToAnyOfGameplayTagContainerChanged ``

## `` AbilitySystemBlueprintLibrary:BindEventWrapperToAnyOfGameplayTagsChanged ``

Выполняет привязку к изменениям в указанных Tags для указанных тегов, которые принадлежат ASC.
Кэшировать возвращённый дескриптор и вызвать одну из функций \'Unbind\'…\'EventWrapper\', а затем пропустить дескриптор после завершения привязки.
@param Tags                              TArray тега FGameplayTag, по которому поддерживается отслеживание изменений
@param BindingObject                     UObject, которому принадлежит событие (обычно это он сам)
@param GameplayTagChangedEventWrapperDelegate Событие изменения тегов для активации
@param bExecuteImmediatelyIfTagApplied   Если установлено значение true, привязанное событие будет немедленно запущено, если у нас уже есть этот тег.
@param TagListeningPolicy                Будем ли мы следить за любым изменением тегов или только за тем, которое применено/удалено.
@return                                  FGameplayTagChangedEventWrapperSpecHandle Дескриптор, на основании которого этот запрос на привязку может остаться без привязки.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:BindEventWrapperToAnyOfGameplayTagsChanged ``

## `` AbilitySystemBlueprintLibrary:BindEventWrapperToGameplayTagChanged ``

Выполняет привязку к изменениям в указанном Tag для указанных тегов, которые принадлежат ASC.
Кэшировать возвращённый дескриптор и вызвать одну из функций \'Unbind\'…\'EventWrapper\', а затем пропустить дескриптор после завершения привязки.
@param Tag                               FGameplayTag, по которому поддерживается отслеживание изменений
@param BindingObject                     UObject, которому принадлежит событие (обычно это он сам)
@param GameplayTagChangedEventWrapperDelegate Событие изменения тегов для активации
@param bExecuteImmediatelyIfTagApplied   Если установлено значение true, привязанное событие будет немедленно запущено, если у нас уже есть этот тег.
@param TagListeningPolicy                Будем ли мы следить за любым изменением тегов или только за тем, которое применено/удалено.
@return                                  FGameplayTagChangedEventWrapperSpecHandle Дескриптор, на основании которого этот запрос на привязку может остаться без привязки.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:BindEventWrapperToGameplayTagChanged ``

## `` AbilitySystemBlueprintLibrary:BreakGameplayCueParameters ``

Исходное прерывание, чтобы избежать работы с квантованными векторными типами

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:BreakGameplayCueParameters ``

## `` AbilitySystemBlueprintLibrary:CloneSpecHandle ``

Создать дескриптор спецификации, клонировать другой

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:CloneSpecHandle ``

## `` AbilitySystemBlueprintLibrary:Conv_ScalableFloatToDouble ``

Преобразует указанное масштабируемое число с плавающей запятой в значение на заданном уровне.

@param Input Масштабируемое число с плавающей запятой для получения значения
@param Level Уровень, в соответствии с которым нужно получить значение
@return Возвращает значение с плавающей запятой двойной точности на заданном уровне, полученное из масштабируемого числа с плавающей запятой

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:Conv_ScalableFloatToDouble ``

## `` AbilitySystemBlueprintLibrary:Conv_ScalableFloatToFloat ``

Преобразует указанное масштабируемое число с плавающей запятой в значение на заданном уровне.

@param Input Масштабируемое число с плавающей запятой для получения значения
@param Level Уровень, для которого нужно получить значение
@return Возвращает значение с плавающей запятой одинарной точности на заданном уровне, полученное из масштабируемого числа с плавающей запятой

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:Conv_ScalableFloatToFloat ``

## `` AbilitySystemBlueprintLibrary:DoesGameplayCueMeetTagRequirements ``

Возвращает true, если агрегированные исходные и целевые теги из спецификации эффекта соответствуют требованиям тегов

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:DoesGameplayCueMeetTagRequirements ``

## `` AbilitySystemBlueprintLibrary:DoesTargetDataContainActor ``

Возвращает true, если данные TargetData нацелены на переданный актор

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:DoesTargetDataContainActor ``

## `` AbilitySystemBlueprintLibrary:EffectContextAddHitResult ``

Добавляет результат попадания в контексте эффекта

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:EffectContextAddHitResult ``

## `` AbilitySystemBlueprintLibrary:EffectContextGetEffectCauser ``

Получает физический актор, который вызвал эффект, возможно, снаряд или оружие

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:EffectContextGetEffectCauser ``

## `` AbilitySystemBlueprintLibrary:EffectContextGetHitResult ``

Извлекает результат попадания из контекста эффекта, если он задан

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:EffectContextGetHitResult ``

## `` AbilitySystemBlueprintLibrary:EffectContextGetInstigatorActor ``

Получает инициирующий актор EffectContext (содержащего компонент системы способностей)

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:EffectContextGetInstigatorActor ``

## `` AbilitySystemBlueprintLibrary:EffectContextGetOrigin ``

Получает местоположение начала эффекта

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:EffectContextGetOrigin ``

## `` AbilitySystemBlueprintLibrary:EffectContextGetOriginalInstigatorActor ``

Получает исходный актор-инициатор, который запустил цепочку событий для обеспечения этого эффекта

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:EffectContextGetOriginalInstigatorActor ``

## `` AbilitySystemBlueprintLibrary:EffectContextGetSourceObject ``

Получает исходный объект эффекта.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:EffectContextGetSourceObject ``

## `` AbilitySystemBlueprintLibrary:EffectContextHasHitResult ``

Возвращает true, если в контексте эффекта имеется действительный результат попадания

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:EffectContextHasHitResult ``

## `` AbilitySystemBlueprintLibrary:EffectContextIsInstigatorLocallyControlled ``

Возвращает значение true, если инициировавший компонент системы способностей управляется локально

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:EffectContextIsInstigatorLocallyControlled ``

## `` AbilitySystemBlueprintLibrary:EffectContextIsValid ``

Возвращает true, если этот контекст когда-либо был инициализирован

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:EffectContextIsValid ``

## `` AbilitySystemBlueprintLibrary:EffectContextSetOrigin ``

Устанавливает местоположение начала эффекта

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:EffectContextSetOrigin ``

## `` AbilitySystemBlueprintLibrary:EqualEqual_ActiveGameplayEffectHandle ``

Оператор равенства для двух дескрипторов активных эффектов игрового процесса

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:EqualEqual_ActiveGameplayEffectHandle ``

## `` AbilitySystemBlueprintLibrary:EqualEqual_GameplayAbilitySpecHandle ``

Оператор равенства для двух дескрипторов спецификаций способностей игрового процесса

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:EqualEqual_GameplayAbilitySpecHandle ``

## `` AbilitySystemBlueprintLibrary:EqualEqual_GameplayAttributeGameplayAttribute ``

Оператор простого равенства атрибутов игрового процесса

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:EqualEqual_GameplayAttributeGameplayAttribute ``

## `` AbilitySystemBlueprintLibrary:EvaluateAttributeValueWithTags ``

Возвращает значение атрибута из компонента системы способностей AbilitySystem после его оценки с помощью исходных и целевых тегов. bSuccess указывает на успешное или неудачное выполнение этой операции.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:EvaluateAttributeValueWithTags ``

## `` AbilitySystemBlueprintLibrary:EvaluateAttributeValueWithTagsAndBase ``

Возвращает значение атрибута из компонента системы способностей AbilitySystem после его оценки с помощью исходных и целевых тегов с использованием переданного базового значения вместо реального базового значения. bSuccess указывает на успешное или неудачное выполнение этой операции.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:EvaluateAttributeValueWithTagsAndBase ``

## `` AbilitySystemBlueprintLibrary:FilterTargetData ``

Создаёт новый дескриптор целевых данных с фильтрацией данных

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:FilterTargetData ``

## `` AbilitySystemBlueprintLibrary:ForwardGameplayCueToTarget ``

Перенаправляет игровую звуковую схему на другой объект интерфейса игровой звуковой схемы

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:ForwardGameplayCueToTarget ``

## `` AbilitySystemBlueprintLibrary:GetAbilitySystemComponent ``

Пытается найти компонент системы способностей у актора, будет использовать AbilitySystemInterface или вернётся к поиску компонента

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetAbilitySystemComponent ``

## `` AbilitySystemBlueprintLibrary:GetAbilitySystemComponentFromActiveGameplayEffectHandle ``

Возвращает AbilitySystemComponent из ActiveGameplayEffectHandle.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetAbilitySystemComponentFromActiveGameplayEffectHandle ``

## `` AbilitySystemBlueprintLibrary:GetActiveGameplayEffectDebugString ``

Возвращает строку отладки для отображения

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetActiveGameplayEffectDebugString ``

## `` AbilitySystemBlueprintLibrary:GetActiveGameplayEffectExpectedEndTime ``

Возвращает ожидаемое время окончания (когда предполагается, что срок действия эффекта игрового процесса истечёт) для заданного элемента GameplayEffect (обратите внимание, что другой пользователь может удалить или изменить его до того, как это произойдёт!)

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetActiveGameplayEffectExpectedEndTime ``

## `` AbilitySystemBlueprintLibrary:GetActiveGameplayEffectRemainingDuration ``

Возвращает общую длительность заданного GameplayEffect; обычно равно ExpectedEndTime за вычетом текущего времени

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetActiveGameplayEffectRemainingDuration ``

## `` AbilitySystemBlueprintLibrary:GetActiveGameplayEffectStackCount ``

Возвращает текущее количество стеков активного игрового эффекта. Вернёт 0, если игровой эффект больше не активен.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetActiveGameplayEffectStackCount ``

## `` AbilitySystemBlueprintLibrary:GetActiveGameplayEffectStackLimitCount ``

Возвращает ограниченное количество стеков активного игрового эффекта. Вернёт 0, если игровой эффект больше не активен.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetActiveGameplayEffectStackLimitCount ``

## `` AbilitySystemBlueprintLibrary:GetActiveGameplayEffectStartTime ``

Возвращает время начала (время добавления эффекта игрового процесса) для заданного эффекта игрового процесса

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetActiveGameplayEffectStartTime ``

## `` AbilitySystemBlueprintLibrary:GetActiveGameplayEffectTotalDuration ``

Возвращает общую длительность заданного GameplayEffect

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetActiveGameplayEffectTotalDuration ``

## `` AbilitySystemBlueprintLibrary:GetActorByIndex ``

Возвращает актора, который хранится в контексте эффекта, используемом этой схемой

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetActorByIndex ``

## `` AbilitySystemBlueprintLibrary:GetActorCount ``

Возвращает количество акторов, которые хранятся в контексте эффекта, используемом этой схемой

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetActorCount ``

## `` AbilitySystemBlueprintLibrary:GetActorsFromTargetData ``

Возвращает все целевые акторы по заданному индексу

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetActorsFromTargetData ``

## `` AbilitySystemBlueprintLibrary:GetAllActorsFromTargetData ``

Возвращает все целевые акторы

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetAllActorsFromTargetData ``

## `` AbilitySystemBlueprintLibrary:GetAssetTags ``

Возврат всех тегов ресурса данной GameplayEffectSpec: как из ресурса эффекта игрового процесса, так и из числа тегов динамического ресурса.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetAssetTags ``

## `` AbilitySystemBlueprintLibrary:GetDataCountFromTargetData ``

Возвращает количество целевых объектов данных, не обязательно количество отдельных целей

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetDataCountFromTargetData ``

## `` AbilitySystemBlueprintLibrary:GetDebugStringFromGameplayAttribute ``

Возвращает представление FString класса и названия набора атрибутов игрового процесса в форме AttrSetName.AttrName (или просто AttrName, если не является частью набора).

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetDebugStringFromGameplayAttribute ``

## `` AbilitySystemBlueprintLibrary:GetDurationPolicyFromGameplayEffectSpecHandle ``

Возвращает политику длительности GameplayEffectSpec.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetDurationPolicyFromGameplayEffectSpecHandle ``

## `` AbilitySystemBlueprintLibrary:GetEffectContext ``

Получает дескриптор контекста эффекта GameplayEffectSpec

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetEffectContext ``

## `` AbilitySystemBlueprintLibrary:GetFloatAttribute ``

Возвращает значение атрибута из компонента системы способностей, принадлежащего актору.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetFloatAttribute ``

## `` AbilitySystemBlueprintLibrary:GetFloatAttributeBase ``

Возвращает базовое значение атрибута из компонента системы способностей, принадлежащего актору.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetFloatAttributeBase ``

## `` AbilitySystemBlueprintLibrary:GetFloatAttributeBaseFromAbilitySystemComponent ``

Возвращает базовое значение атрибута из компонента системы способностей AbilitySystemComponent.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetFloatAttributeBaseFromAbilitySystemComponent ``

## `` AbilitySystemBlueprintLibrary:GetFloatAttributeFromAbilitySystemComponent ``

Возвращает значение атрибута из компонента системы способностей AbilitySystem.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetFloatAttributeFromAbilitySystemComponent ``

## `` AbilitySystemBlueprintLibrary:GetGameplayAbilityFromSpecHandle ``

Предоставляет объект способности игрового процесса, связанный с дескриптором спецификации способности
Это может быть экземпляр способности или, если используются общие способности, объект класса по умолчанию

@param AbilitySpec Спецификация способности игрового процесса, из которой требуется получить объект
@param bIsInstance Задать true, если это экземпляр способности, а не общая CDO

@return Указатель объекта способности игрового процесса

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetGameplayAbilityFromSpecHandle ``

## `` AbilitySystemBlueprintLibrary:GetGameplayCueDirection ``

Получает наилучшее нормализованное направление эффекта для этой игровой звуковой схемы. Это полезно для эффектов, требующих направления атаки врага. Возвращает значение true, если можно вычислить допустимое направление.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetGameplayCueDirection ``

## `` AbilitySystemBlueprintLibrary:GetGameplayCueEndLocationAndNormal ``

Получает наилучшее конечное положение и нормальное направление для этой игровой звуковой схемы. Если есть данные о результате попадания, функция вернёт их. В противном случае она вернёт местоположение/вращение целевого актора. Если ничего из этого недоступно, функция вернёт false.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetGameplayCueEndLocationAndNormal ``

## `` AbilitySystemBlueprintLibrary:GetGameplayEffectAssetTags ``

Возвращает все теги, которые эффект игрового процесса *имеет* (которые обозначают сам ресурс эффекта игрового процесса) и *не* предоставляет какому-либо актору.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetGameplayEffectAssetTags ``

## `` AbilitySystemBlueprintLibrary:GetGameplayEffectFromActiveEffectHandle ``

Возвращает CDO эффекта игрового процесса от активного дескриптора.
Эта ссылка считается ссылкой только для чтения,
но вы можете использовать её для считывания дополнительных сведений об эффекте игрового процесса, например значка, описания и т. д.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetGameplayEffectFromActiveEffectHandle ``

## `` AbilitySystemBlueprintLibrary:GetGameplayEffectFromSpecHandle ``

Получение определения GameplayEffect из GameplayEffectSpecHandle.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetGameplayEffectFromSpecHandle ``

## `` AbilitySystemBlueprintLibrary:GetGameplayEffectGrantedTags ``

Возвращает все теги, которые эффект игрового процесса предоставляет целевому актору

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetGameplayEffectGrantedTags ``

## `` AbilitySystemBlueprintLibrary:GetGameplayEffectUIData ``

Возвращает данные интерфейса для класса эффекта игрового процесса (если они есть)

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetGameplayEffectUIData ``

## `` AbilitySystemBlueprintLibrary:GetGrantedTags ``

Возврат всех тегов, которые предоставила эта GameplayEffectSpec: как из ресурса эффекта игрового процесса, так и из числа предоставленных динамических тегов.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetGrantedTags ``

## `` AbilitySystemBlueprintLibrary:GetHitResult ``

Возвращает результат попадания, сохранённый в контексте эффекта, если он действителен

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetHitResult ``

## `` AbilitySystemBlueprintLibrary:GetHitResultFromTargetData ``

Возвращает результат попадания для заданного индекса, если он существует

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetHitResultFromTargetData ``

## `` AbilitySystemBlueprintLibrary:GetInstigatorActor ``

Получает инициирующий актор GameplayCue (содержащий компонент системы способностей)

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetInstigatorActor ``

## `` AbilitySystemBlueprintLibrary:GetInstigatorTransform ``

Получает инициирующее местоположение в мире

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetInstigatorTransform ``

## `` AbilitySystemBlueprintLibrary:GetModifiedAttributeMagnitude ``

Получает величину изменения для атрибута в ПРИМЕНЁННОМ GameplayEffectSpec.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetModifiedAttributeMagnitude ``

## `` AbilitySystemBlueprintLibrary:GetOrigin ``

Получает инициирующее местоположение в мире

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetOrigin ``

## `` AbilitySystemBlueprintLibrary:GetTargetDataEndPoint ``

Возвращает конечную точку для заданного индекса, если он существует

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetTargetDataEndPoint ``

## `` AbilitySystemBlueprintLibrary:GetTargetDataEndPointTransform ``

Возвращает преобразование конечной точки для заданного индекса, если он существует

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetTargetDataEndPointTransform ``

## `` AbilitySystemBlueprintLibrary:GetTargetDataOrigin ``

Возвращает начало координат для заданного индекса, если он существует

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:GetTargetDataOrigin ``

## `` AbilitySystemBlueprintLibrary:HasAnyAbilitiesWithAssetTag ``

Возвращает значение true, если в ASC заданы какие-либо способности, имеющие определённый тег ресурса.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:HasAnyAbilitiesWithAssetTag ``

## `` AbilitySystemBlueprintLibrary:HasHitResult ``

Проверяет, содержит ли контекст эффекта сохранённый результат попадания внутри

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:HasHitResult ``

## `` AbilitySystemBlueprintLibrary:IsActiveGameplayEffectHandleActive ``

Возвращает данные о том, представляет или нет дескриптор активного эффекта игрового процесса действительный и активный эффект игрового процесса.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:IsActiveGameplayEffectHandleActive ``

## `` AbilitySystemBlueprintLibrary:IsActiveGameplayEffectHandleValid ``

Возвращает данные о том, содержит или нет дескриптор эффекта игрового процесса действительное значение дескриптора, независимо от того, истёк срок действия эффекта или нет.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:IsActiveGameplayEffectHandleValid ``

## `` AbilitySystemBlueprintLibrary:IsDurationGameplayEffectSpecHandle ``

Возвращает данные о том, представляет или нет GameplayEffectSpecHandle эффект игрового процесса, растянутый по времени.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:IsDurationGameplayEffectSpecHandle ``

## `` AbilitySystemBlueprintLibrary:IsGameplayAbilityActive ``

Возвращает true, если переданный экземпляр игровой способности активен (активирован и ещё не завершён).

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:IsGameplayAbilityActive ``

## `` AbilitySystemBlueprintLibrary:IsInstigatorLocallyControlled ``

Возвращает значение true, если компонент системы способностей, породивший эту звуковую схему, управляется локально

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:IsInstigatorLocallyControlled ``

## `` AbilitySystemBlueprintLibrary:IsInstigatorLocallyControlledPlayer ``

Возвращает значение true, если компонент системы способностей, породивший эту звуковую схему, управляется игроком локально

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:IsInstigatorLocallyControlledPlayer ``

## `` AbilitySystemBlueprintLibrary:IsValid ``

Возвращает значение true, если атрибут действительно существует

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:IsValid ``

## `` AbilitySystemBlueprintLibrary:MakeFilterHandle ``

Создать дескриптор для фильтрации целевых данных, заполнив все поля

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:MakeFilterHandle ``

## `` AbilitySystemBlueprintLibrary:MakeGameplayCueParameters ``

Исходное создание, чтобы избежать работы с квантованными векторными типами

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:MakeGameplayCueParameters ``

## `` AbilitySystemBlueprintLibrary:MakeSpecHandleByClass ``

Создать дескриптор спецификации, заполнив все поля

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:MakeSpecHandleByClass ``

## `` AbilitySystemBlueprintLibrary:NotEqual_ActiveGameplayEffectHandle ``

Оператор неравенства двух дескрипторов активных эффектов игрового процесса

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:NotEqual_ActiveGameplayEffectHandle ``

## `` AbilitySystemBlueprintLibrary:NotEqual_GameplayAbilitySpecHandle ``

Оператор неравенства двух дескрипторов характеристик способностей игрового процесса

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:NotEqual_GameplayAbilitySpecHandle ``

## `` AbilitySystemBlueprintLibrary:NotEqual_GameplayAttributeGameplayAttribute ``

Оператор простого неравенства атрибутов игрового процесса

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:NotEqual_GameplayAttributeGameplayAttribute ``

## `` AbilitySystemBlueprintLibrary:RemoveGameplayTags ``

Вручную удаляет набор тегов указанного актора

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:RemoveGameplayTags ``

## `` AbilitySystemBlueprintLibrary:RemoveLooseGameplayTags ``

Вручную удаляет набор тегов из указанного актора и, при необходимости, копирует их.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:RemoveLooseGameplayTags ``

## `` AbilitySystemBlueprintLibrary:SendGameplayEventToActor ``

Эту функцию можно использовать для активации способности у соответствующего актора с помощью полезных данных.

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:SendGameplayEventToActor ``

## `` AbilitySystemBlueprintLibrary:SetDuration ``

Ручная установка длительности указанного эффекта

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:SetDuration ``

## `` AbilitySystemBlueprintLibrary:SetStackCount ``

Задаёт StackCount в GameplayEffectSpec на указанное количество (до применения)

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:SetStackCount ``

## `` AbilitySystemBlueprintLibrary:SetStackCountToMax ``

Устанавливает для StackCount в GameplayEffectSpec максимальное количество, определённое в GameplayEffect

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:SetStackCountToMax ``

## `` AbilitySystemBlueprintLibrary:TargetDataHasActor ``

Возвращает значение true, если в заданных TargetData указан хотя бы 1 целевой актор

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:TargetDataHasActor ``

## `` AbilitySystemBlueprintLibrary:TargetDataHasEndPoint ``

Возвращает true, если целевые данные имеют конечную точку

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:TargetDataHasEndPoint ``

## `` AbilitySystemBlueprintLibrary:TargetDataHasHitResult ``

Возвращает true, если целевые данные имеют результат попадания

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:TargetDataHasHitResult ``

## `` AbilitySystemBlueprintLibrary:TargetDataHasOrigin ``

Возвращает true, если целевые данные имеют происхождение

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:TargetDataHasOrigin ``

## `` AbilitySystemBlueprintLibrary:UnbindAllGameplayTagChangedEventWrappersForHandle ``

Отвязывает событие изменения метки оболочки события, привязанной с помощью метода BindEventWrapper<to gameplay tag(s)> к заданному дескриптору.
(ожидается отвязка 1 или нет)
@param Handle     FGameplayTagChangedEventWrapperSpecHandle Дескриптор, указываемый при привязке к делегату

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:UnbindAllGameplayTagChangedEventWrappersForHandle ``

## `` AbilitySystemBlueprintLibrary:UnbindGameplayTagChangedEventWrapperForHandle ``

Отвязывает событие изменения метки оболочки события, привязанной с помощью метода BindEventWrapper<to gameplay tag(s)> к заданному дескриптору для конкретной метки.
 и были привязаны к указанной метке.
(ожидается отвязка 1 или нет, вызов имеет смысл, только если первоначальная привязка была предназначена для прослушивания нескольких меток).
@param Tag        FGameplayTag, от которого выполняется отвязка
@param Handle     Дескриптор int, указываемый при привязке к делегату

`` /Script/GameplayAbilities.AbilitySystemBlueprintLibrary:UnbindGameplayTagChangedEventWrapperForHandle ``

## `` AbilitySystemCheatManagerExtension:AbilityActivate ``

Активировать ранее предоставленную способность GameplayAbility у ответственного игрока

`` /Script/GameplayAbilities.AbilitySystemCheatManagerExtension:AbilityActivate ``

## `` AbilitySystemCheatManagerExtension:AbilityCancel ``

Отменить ранее активированную способность GameplayAbility у ответственного игрока

`` /Script/GameplayAbilities.AbilitySystemCheatManagerExtension:AbilityCancel ``

## `` AbilitySystemCheatManagerExtension:AbilityGrant ``

Предоставить указанную способность GameplayAbility ответственному игроку

`` /Script/GameplayAbilities.AbilitySystemCheatManagerExtension:AbilityGrant ``

## `` AbilitySystemCheatManagerExtension:AbilityListGranted ``

Вывести список всех способностей, предоставленных ответственному игроку

`` /Script/GameplayAbilities.AbilitySystemCheatManagerExtension:AbilityListGranted ``

## `` AbilitySystemCheatManagerExtension:EffectApply ``

Применить игровой эффект к ответственному игроку

`` /Script/GameplayAbilities.AbilitySystemCheatManagerExtension:EffectApply ``

## `` AbilitySystemCheatManagerExtension:EffectListActive ``

Перечислить активные игровые эффекты ответственного игрока

`` /Script/GameplayAbilities.AbilitySystemCheatManagerExtension:EffectListActive ``

## `` AbilitySystemCheatManagerExtension:EffectRemove ``

Удалить активный игровой эффект у ответственного игрока

`` /Script/GameplayAbilities.AbilitySystemCheatManagerExtension:EffectRemove ``

## `` AbilitySystemComponent:AreAbilityTagsBlocked ``

Возвращает true, если любые переданные теги заблокированы

`` /Script/GameplayAbilities.AbilitySystemComponent:AreAbilityTagsBlocked ``

## `` AbilitySystemComponent:BP_ApplyGameplayEffectSpecToSelf ``

Применяет ранее созданную спецификацию эффекта игрового процесса к этому компоненту

`` /Script/GameplayAbilities.AbilitySystemComponent:BP_ApplyGameplayEffectSpecToSelf ``

## `` AbilitySystemComponent:BP_ApplyGameplayEffectSpecToTarget ``

Применяет ранее созданную спецификацию эффекта игрового процесса к цели

`` /Script/GameplayAbilities.AbilitySystemComponent:BP_ApplyGameplayEffectSpecToTarget ``

## `` AbilitySystemComponent:BP_ApplyGameplayEffectToSelf ``

Применить эффект игрового процесса к себе

`` /Script/GameplayAbilities.AbilitySystemComponent:BP_ApplyGameplayEffectToSelf ``

## `` AbilitySystemComponent:BP_ApplyGameplayEffectToTarget ``

Применить эффект игрового процесса при передаче на целевой объект

`` /Script/GameplayAbilities.AbilitySystemComponent:BP_ApplyGameplayEffectToTarget ``

## `` AbilitySystemComponent:ClearAbility ``

Удаляет указанную способность.
Будет игнорироваться, если актор не является определяющим.

@param Handle Дескриптор характеристики способности, которую мы хотим удалить

`` /Script/GameplayAbilities.AbilitySystemComponent:ClearAbility ``

## `` AbilitySystemComponent:ClearAllAbilities ``

Удаляет все "данные" способности. Будет проигнорирован, если актор не является полномочным.

`` /Script/GameplayAbilities.AbilitySystemComponent:ClearAllAbilities ``

## `` AbilitySystemComponent:ClearAllAbilitiesWithInputID ``

Отменяет все способности, привязанные к заданному входному идентификатору
Будет игнорироваться, если актор не является полномочным

@param InputId Числовой входной идентификатор удаляемых способностей

`` /Script/GameplayAbilities.AbilitySystemComponent:ClearAllAbilitiesWithInputID ``

## `` AbilitySystemComponent:ClientSetReplicatedEvent ``

Копирует обобщённое реплицированное событие клиенту.

`` /Script/GameplayAbilities.AbilitySystemComponent:ClientSetReplicatedEvent ``

## `` AbilitySystemComponent:FindAllAbilitiesMatchingQuery ``

Возвращает массив со всеми способностями, которые совпадают с предоставленным запросом тега игрового процесса

@param OutAbilityHandles Этот массив будет заполнен соответствующими дескрипторами спецификации способностей
@param Query Gameplay Tag Запрос для сопоставления

`` /Script/GameplayAbilities.AbilitySystemComponent:FindAllAbilitiesMatchingQuery ``

## `` AbilitySystemComponent:FindAllAbilitiesWithInputID ``

Возвращает массив со всеми способностями, привязанными к значению входного идентификатора

@param OutAbilityHandles Этот массив будет заполнен соответствующими дескрипторами характеристик способностей
@param InputId Входной идентификатор для сопоставления

`` /Script/GameplayAbilities.AbilitySystemComponent:FindAllAbilitiesWithInputID ``

## `` AbilitySystemComponent:FindAllAbilitiesWithTags ``

Возвращает массив со всеми способностями, которые совпадают с предоставленными тегами

@param OutAbilityHandles Этот массив будет заполнен соответствующими дескрипторами спецификации способностей
@param Tags Теги игрового процесса для сопоставления
@param bExactMatch Если true, теги должны точно совпадать. В противном случае будут возвращены способности, совпадающие с любым из тегов

`` /Script/GameplayAbilities.AbilitySystemComponent:FindAllAbilitiesWithTags ``

## `` AbilitySystemComponent:GetActiveEffects ``

Возвращает список активных эффектов по запросу

`` /Script/GameplayAbilities.AbilitySystemComponent:GetActiveEffects ``

## `` AbilitySystemComponent:GetActiveEffectsWithAllTags ``

Возвращает список активных эффектов, имеющих все переданные теги

`` /Script/GameplayAbilities.AbilitySystemComponent:GetActiveEffectsWithAllTags ``

## `` AbilitySystemComponent:GetAllAbilities ``

Возвращает массив со всеми предоставленными дескрипторами способностей
ПРИМЕЧАНИЕ: в настоящий момент не включает в себя способности, которые находятся в процессе активации

@param OutAbilityHandles Этот массив может быть заполнен предоставленными дескрипторами спецификации способностей

`` /Script/GameplayAbilities.AbilitySystemComponent:GetAllAbilities ``

## `` AbilitySystemComponent:GetAllAttributes ``

Возвращает список всех атрибутов для этого компонента системы способностей

`` /Script/GameplayAbilities.AbilitySystemComponent:GetAllAttributes ``

## `` AbilitySystemComponent:GetAttributeSet ``

Возвращает ссылку на экземпляр набора атрибутов, если он существует в этом компоненте

@param AttributeSetClass Тип искомого набора атрибутов
@param bFound Установить значение true, если существует экземпляр набора атрибутов

`` /Script/GameplayAbilities.AbilitySystemComponent:GetAttributeSet ``

## `` AbilitySystemComponent:GetGameplayAttributeValue ``

Возвращает текущее значение заданного атрибута игрового процесса или ноль, если атрибут не найден.
ПРИМЕЧАНИЕ: при этом не учитываются прогнозируемые модификаторы эффектов игровых процессов, поэтому значение может быть неточным для клиентов в любое время.

@param Attribute Запрашиваемый атрибут игрового процесса
@param bFound Установить значение true, если атрибут существует в этом компоненте

`` /Script/GameplayAbilities.AbilitySystemComponent:GetGameplayAttributeValue ``

## `` AbilitySystemComponent:GetGameplayEffectCount ``

Получить счётчик эффекта указанного источника в компоненте системы способностей. Для эффектов, не добавляемых в стек, это сумма всех активных экземпляров.
Для эффектов, добавляемых в стек, это сумма всех допустимых значений количества стеков. Если указан инициатор, учитываются только эффекты от него.

@param SourceGameplayEffect                                  Эффект, для которого необходимо производить подсчёт
@param OptionalInstigatorFilterComponent             Если указано, учитываются только эффекты, применяемые этим компонентом системы способностей

@return Счётчик эффекта указанного источника

`` /Script/GameplayAbilities.AbilitySystemComponent:GetGameplayEffectCount ``

## `` AbilitySystemComponent:GetGameplayEffectCount_IfLoaded ``

Получить счётчик эффекта указанного источника в компоненте системы способностей. Для эффектов, не добавляемых в стек, это сумма всех активных экземпляров.
Для эффектов, добавляемых в стек, это сумма всех допустимых значений количества стеков. Если указан инициатор, учитываются только эффекты от него.

@param SoftSourceGameplayEffect                              Эффект, для которого необходимо производить подсчёт. Если в настоящее время не загружено, счётчик равен 0
@param OptionalInstigatorFilterComponent             Если указано, учитываются только эффекты, применяемые этим компонентом системы способностей

@return Счётчик эффекта указанного источника

`` /Script/GameplayAbilities.AbilitySystemComponent:GetGameplayEffectCount_IfLoaded ``

## `` AbilitySystemComponent:GetGameplayEffectMagnitude ``

Необработанный метод доступа для запроса величины эффекта игрового процесса, который необязательно будет правильным. Как внешний код (интерфейс и т. д.) должен задавать вопросы, например \'насколько этот эффект игрового процесса изменяет урон\'
(скорее всего, это требуется отловить это уже на сервере — после нанесения урона можно получить полный дамп/историю того, как это значение достигло текущего уровня. При этом всё равно могут потребоваться методики опроса, подобные указанным ниже (каким будет урон)

`` /Script/GameplayAbilities.AbilitySystemComponent:GetGameplayEffectMagnitude ``

## `` AbilitySystemComponent:GetGameplayTagCount ``

Возвращает текущее количество заданного тега игрового процесса.
Включает в себя как свободные теги, так и теги, предоставляемые игровыми эффектами и способностями.
Эта функция может быть вызвана на клиенте, но она может не отображать самое последнее количество на сервере.

@param GameplayTag Запрашиваемый тег игрового процесса

`` /Script/GameplayAbilities.AbilitySystemComponent:GetGameplayTagCount ``

## `` AbilitySystemComponent:GetUserAbilityActivationInhibited ``

Она предназначена для блокировки активации способности с точки зрения ввода. (Например, открывается меню, другой игровой механизм захватывает весь ввод и т. д.)
Её следует вызывать только для локальных игроков.
Эту функцию не следует использовать для реализации таких игровых механик, как глушение или отключение. Это следует делать с помощью игровых эффектов.

`` /Script/GameplayAbilities.AbilitySystemComponent:GetUserAbilityActivationInhibited ``

## `` AbilitySystemComponent:InputCancel ``

Отправляет локальному игроку событие отмены ввода, уведомляющее о способностях

`` /Script/GameplayAbilities.AbilitySystemComponent:InputCancel ``

## `` AbilitySystemComponent:InputConfirm ``

Отправляет локальному игроку событие подтверждения ввода, уведомляющее о способностях

`` /Script/GameplayAbilities.AbilitySystemComponent:InputConfirm ``

## `` AbilitySystemComponent:IsGameplayCueActive ``

Позволяет опрашивать для определения активности GameplayCue. Ожидается, что в большинстве случаев обработка GameplayCue будет событийной, но в некоторых случаях может потребоваться проверить активность GameplayCue (например, в схеме с анимацией)

`` /Script/GameplayAbilities.AbilitySystemComponent:IsGameplayCueActive ``

## `` AbilitySystemComponent:K2_GiveAbility ``

Предоставляет способность игрового процесса и возвращает её дескриптор.
Будет игнорироваться, если актор не является определяющим.

@param AbilityClass Тип предоставляемой способности.
@param Level Уровень, на котором предоставляется способность.
@param InputID Идентификатор ввода, к которому привязывается активация способности.

`` /Script/GameplayAbilities.AbilitySystemComponent:K2_GiveAbility ``

## `` AbilitySystemComponent:K2_GiveAbilityAndActivateOnce ``

Предоставляет способность игрового процесса, активирует её один раз, затем удаляет.
Будет игнорироваться, если актор не является определяющим.

@param AbilityClass Тип предоставляемой способности.
@param Level Уровень, на котором предоставляется способность.
@param InputID Идентификатор ввода, к которому привязывается активация способности.

`` /Script/GameplayAbilities.AbilitySystemComponent:K2_GiveAbilityAndActivateOnce ``

## `` AbilitySystemComponent:MakeEffectContext ``

Создаёт EffectContext для владельца данного AbilitySystemComponent

`` /Script/GameplayAbilities.AbilitySystemComponent:MakeEffectContext ``

## `` AbilitySystemComponent:MakeOutgoingSpec ``

Получить исходящий элемент GameplayEffectSpec, готовый для применения к другим элементам.

`` /Script/GameplayAbilities.AbilitySystemComponent:MakeOutgoingSpec ``

## `` AbilitySystemComponent:NetMulticast_InvokeGameplayCueExecuted_FromSpec ``

Не вызывайте эти функции напрямую, вместо этого используйте адаптеры в GameplayCueManager

`` /Script/GameplayAbilities.AbilitySystemComponent:NetMulticast_InvokeGameplayCueExecuted_FromSpec ``

## `` AbilitySystemComponent:PressInputID ``

Отправляет локальному игроку событие нажатия клавиши с указанным идентификатором ввода и информацией обо всех привязанных способностях

@param InputID Соответствующий идентификатор ввода

`` /Script/GameplayAbilities.AbilitySystemComponent:PressInputID ``

## `` AbilitySystemComponent:ReleaseInputID ``

Отправляет локальному игроку событие отпускания клавиши с указанным идентификатором ввода и информацией обо всех привязанных способностях
@param InputID Соответствующий идентификатор ввода

`` /Script/GameplayAbilities.AbilitySystemComponent:ReleaseInputID ``

## `` AbilitySystemComponent:RemoveActiveEffectsWithAppliedTags ``

Удаляет все активные эффекты, применяющие какие-либо теги из раздела "Теги"

`` /Script/GameplayAbilities.AbilitySystemComponent:RemoveActiveEffectsWithAppliedTags ``

## `` AbilitySystemComponent:RemoveActiveEffectsWithGrantedTags ``

Удаляет все активные эффекты, предоставляющие какие-либо теги из раздела "Теги"

`` /Script/GameplayAbilities.AbilitySystemComponent:RemoveActiveEffectsWithGrantedTags ``

## `` AbilitySystemComponent:RemoveActiveEffectsWithSourceTags ``

Удаляет все активные эффекты с записанными тегами источника, содержащими какие-либо теги из раздела "Теги"

`` /Script/GameplayAbilities.AbilitySystemComponent:RemoveActiveEffectsWithSourceTags ``

## `` AbilitySystemComponent:RemoveActiveEffectsWithTags ``

Удаляет все активные эффекты, содержащие какие-либо теги из раздела "Теги"

`` /Script/GameplayAbilities.AbilitySystemComponent:RemoveActiveEffectsWithTags ``

## `` AbilitySystemComponent:RemoveActiveGameplayEffect ``

Удаляет указанные эффекты игрового процесса по дескриптору.
@param Handle                                                         Дескриптор эффекта игрового процесса, который нужно удалить
@param StacksToRemove                                         Количество стеков, которые нужно удалить. –1 означает, что нужно удалить все

@return Удалён эффект или нет.

`` /Script/GameplayAbilities.AbilitySystemComponent:RemoveActiveGameplayEffect ``

## `` AbilitySystemComponent:RemoveActiveGameplayEffectBySourceEffect ``

Удалить активные игровые эффекты, определённые указанным классом эффектов

@param GameplayEffect                                        Класс удаляемого игрового эффекта; если стоит значение null, ничего не происходит
@param InstigatorAbilitySystemComponent      Если параметр указан, удаляются только игровые эффекты, применённые через этот компонент системы способностей инициатора
@param StacksToRemove                                        Количество удаляемых стеков; –1 означает "удалить все"

`` /Script/GameplayAbilities.AbilitySystemComponent:RemoveActiveGameplayEffectBySourceEffect ``

## `` AbilitySystemComponent:ServerCurrentMontageJumpToSectionName ``

Функция RPC, вызываемая из CurrentMontageJumpToSection, копируется на другие клиенты

`` /Script/GameplayAbilities.AbilitySystemComponent:ServerCurrentMontageJumpToSectionName ``

## `` AbilitySystemComponent:ServerCurrentMontageSetNextSectionName ``

Функция RPC, вызываемая из CurrentMontageSetNextSectionName, копируется на другие клиенты

`` /Script/GameplayAbilities.AbilitySystemComponent:ServerCurrentMontageSetNextSectionName ``

## `` AbilitySystemComponent:ServerCurrentMontageSetPlayRate ``

Функция RPC, вызываемая из CurrentMontageSetPlayRate, копируется на другие клиенты

`` /Script/GameplayAbilities.AbilitySystemComponent:ServerCurrentMontageSetPlayRate ``

## `` AbilitySystemComponent:ServerPrintDebug_Request ``

Попросить сервер отправить информацию отладки системы способности обратно клиенту через ClientPrintDebug_Response

`` /Script/GameplayAbilities.AbilitySystemComponent:ServerPrintDebug_Request ``

## `` AbilitySystemComponent:ServerPrintDebug_RequestWithStrings ``

То же, что и ServerPrintDebug_Request, но включает строки отладки клиента, с тем чтобы сервер мог включить их в повторы

`` /Script/GameplayAbilities.AbilitySystemComponent:ServerPrintDebug_RequestWithStrings ``

## `` AbilitySystemComponent:ServerSetInputPressed ``

Копирование состояния прямого ввода. Будет вызвано в случае, если bReplicateInputDirectly имеет значение true для способности. Как правило, эту функцию не стоит использовать. (Вместо неё следует использовать типовые реплицированные события)

`` /Script/GameplayAbilities.AbilitySystemComponent:ServerSetInputPressed ``

## `` AbilitySystemComponent:ServerSetReplicatedEvent ``

Копирует типовое реплицированное событие на сервер.

`` /Script/GameplayAbilities.AbilitySystemComponent:ServerSetReplicatedEvent ``

## `` AbilitySystemComponent:ServerSetReplicatedEventWithPayload ``

Копирует типовое реплицированное событие на сервер с полезными данными.

`` /Script/GameplayAbilities.AbilitySystemComponent:ServerSetReplicatedEventWithPayload ``

## `` AbilitySystemComponent:ServerSetReplicatedTargetData ``

Копирует данные прицеливания на сервер

`` /Script/GameplayAbilities.AbilitySystemComponent:ServerSetReplicatedTargetData ``

## `` AbilitySystemComponent:ServerSetReplicatedTargetDataCancelled ``

Копирует на сервер, для которого было отменено прицеливание

`` /Script/GameplayAbilities.AbilitySystemComponent:ServerSetReplicatedTargetDataCancelled ``

## `` AbilitySystemComponent:SetActiveGameplayEffectLevel ``

Обновляет уровень уже применённого эффекта игрового процесса. Обеспечивает "плавность" изменения, которое не выглядит как удаление/повторное применение эффекта

`` /Script/GameplayAbilities.AbilitySystemComponent:SetActiveGameplayEffectLevel ``

## `` AbilitySystemComponent:SetActiveGameplayEffectLevelUsingQuery ``

Обновляет уровень уже применённого эффекта игрового процесса. Обеспечивает "плавность" изменения, которое не выглядит как удаление/повторное применение эффекта

`` /Script/GameplayAbilities.AbilitySystemComponent:SetActiveGameplayEffectLevelUsingQuery ``

## `` AbilitySystemComponent:SetUserAbilityActivationInhibited ``

Отключить или включить для локального пользователя возможность активировать способности. Следует использовать только для запрета, связанного с вводом/интерфейсом и т. д. Не использовать для игровой механики.

`` /Script/GameplayAbilities.AbilitySystemComponent:SetUserAbilityActivationInhibited ``

## `` AbilitySystemComponent:TargetCancel ``

Любые активные целевые акторы будут остановлены и отменены, при этом не будут возвращены данные прицеливания

`` /Script/GameplayAbilities.AbilitySystemComponent:TargetCancel ``

## `` AbilitySystemComponent:TargetConfirm ``

Любые активные целевые акторы получат команду остановки, при этом будут возвращены данные прицеливания

`` /Script/GameplayAbilities.AbilitySystemComponent:TargetConfirm ``

## `` AbilitySystemComponent:TryActivateAbilitiesByTag ``

Пытается активировать каждую способность игрового процесса, соответствующую заданному тегу и DoesAbilitySatisfyTagRequirements().
Возвращает значение true, если произошла попытка активации. Может активировать более одной способности, при этом впоследствии способность может не сработать.
Если bAllowRemoteActivation имеет значение true, функция будет удалённо активировать локальные или серверные способности, если false, то будет пытаться активировать способности только локально.

`` /Script/GameplayAbilities.AbilitySystemComponent:TryActivateAbilitiesByTag ``

## `` AbilitySystemComponent:TryActivateAbility ``

Попытки активировать данную способность, перед этим будут проверяться затраты и требования.
Возвращает true, если считает, что произошла активация, но может возвращать ложные срабатывания из-за сбоя при последующей активации.
Если bAllowRemoteActivation имеет значение true, он будет удалённо активировать локальные/серверные способности, если false, то будет выполнена только попытка активации способности локально

`` /Script/GameplayAbilities.AbilitySystemComponent:TryActivateAbility ``

## `` AbilitySystemComponent:TryActivateAbilityByClass ``

Попытки активировать переданную способность. Перед этим будут проверяться затраты и требования.
Возвращает true, если считает, что произошла активация, но может возвращать ложные срабатывания из-за сбоя при последующей активации.
Если bAllowRemoteActivation имеет значение true, он будет удалённо активировать локальные/серверные способности, если false, то будет выполнена только попытка активации способности локально

`` /Script/GameplayAbilities.AbilitySystemComponent:TryActivateAbilityByClass ``

## `` AbilitySystemComponent:UpdateActiveGameplayEffectSetByCallerMagnitude ``

Динамическое обновление величины, установленной вызывающим, для активного эффекта игрового процесса

`` /Script/GameplayAbilities.AbilitySystemComponent:UpdateActiveGameplayEffectSetByCallerMagnitude ``

## `` AbilitySystemComponent:UpdateActiveGameplayEffectSetByCallerMagnitudes ``

Динамическое обновление нескольких величин, установленных вызывающим, для активного эффекта игрового процесса

`` /Script/GameplayAbilities.AbilitySystemComponent:UpdateActiveGameplayEffectSetByCallerMagnitudes ``

## `` AbilityTask_ApplyRootMotionConstantForce:ApplyRootMotionConstantForce ``

Приложить силу к движению персонажа

`` /Script/GameplayAbilities.AbilityTask_ApplyRootMotionConstantForce:ApplyRootMotionConstantForce ``

## `` AbilityTask_ApplyRootMotionJumpForce:ApplyRootMotionJumpForce ``

Приложить силу к движению персонажа

`` /Script/GameplayAbilities.AbilityTask_ApplyRootMotionJumpForce:ApplyRootMotionJumpForce ``

## `` AbilityTask_ApplyRootMotionMoveToActorForce:ApplyRootMotionMoveToActorForce ``

Применить силу к движению персонажа для перемещения к целевому актору

`` /Script/GameplayAbilities.AbilityTask_ApplyRootMotionMoveToActorForce:ApplyRootMotionMoveToActorForce ``

## `` AbilityTask_ApplyRootMotionMoveToActorForce:ApplyRootMotionMoveToComponentForce ``

Применить силу к движению персонажа для перемещения к целевому компоненту с относительным местоположением

`` /Script/GameplayAbilities.AbilityTask_ApplyRootMotionMoveToActorForce:ApplyRootMotionMoveToComponentForce ``

## `` AbilityTask_ApplyRootMotionMoveToActorForce:ApplyRootMotionMoveToTargetDataActorForce ``

Приложить силу к движению персонажа, используя индекс в targetData вместо использования актора напрямую.

`` /Script/GameplayAbilities.AbilityTask_ApplyRootMotionMoveToActorForce:ApplyRootMotionMoveToTargetDataActorForce ``

## `` AbilityTask_ApplyRootMotionMoveToForce:ApplyRootMotionMoveToForce ``

Приложить силу к движению персонажа

`` /Script/GameplayAbilities.AbilityTask_ApplyRootMotionMoveToForce:ApplyRootMotionMoveToForce ``

## `` AbilityTask_ApplyRootMotionRadialForce:ApplyRootMotionRadialForce ``

Приложить силу к движению персонажа

`` /Script/GameplayAbilities.AbilityTask_ApplyRootMotionRadialForce:ApplyRootMotionRadialForce ``

## `` AbilityTask_MoveToLocation:MoveToLocation ``

Перемещение в указанное место с использованием векторной кривой (в диапазоне 0–1), если она задана, в противном случае используется кривая значений с плавающей запятой (в диапазоне 0–1) или происходит откат к линейной интерполяции

`` /Script/GameplayAbilities.AbilityTask_MoveToLocation:MoveToLocation ``

## `` AbilityTask_NetworkSyncPoint:WaitNetSync ``

Синхронизировать поток выполнения между клиентом и сервером. В зависимости от SyncType клиент и сервер будут ждать, пока один из них достигнет этого узла или другого узла WaitNetSync способности, прежде чем продолжить выполнение.

BothWait — и клиент, и сервер будут ждать, пока один из них не достигнет узла. (Тот, кто доберётся туда первым, будет ждать другого, прежде чем продолжить).
OnlyServerWait — сигнала клиента ждёт только сервер. Клиент отправляет сигнал и мгновенно продолжает выполнение, не дожидаясь отклика сервера.
OnlyClientWait — сигнала сервера ждёт только клиент. Сервер отправляет сигнал и мгновенно продолжает выполнение, не дожидаясь отклика клиента.

Обратите внимание, что это выполняется "в масштабе экземпляра способности". Эти точки синхронизации не влияют на точки синхронизации в других способностях.

В большинстве случаев будут существовать пути выполнения как на стороне клиента, так и на стороне сервера, подключённые к одному и тому же узлу WaitNetSync. Однако для обеспечения чистоты графа можно использовать отдельные узлы.
 "Сигнал" выполняется "в масштабе экземпляра способности".

`` /Script/GameplayAbilities.AbilityTask_NetworkSyncPoint:WaitNetSync ``

## `` AbilityTask_PlayAnimAndWait:CreatePlayAnimAndWaitProxy ``

Запускает воспроизведение монтажа анимации на акторе аватара и ожидает его завершения
Если параметр StopWhenAbilityEnds имеет значение true, этот монтаж прерывается, если действие способности заканчивается нормальным образом. Воспроизведение всегда останавливается, когда действие способности отменяется явным образом.
При нормальном выполнении метод OnBlendOut вызывается при смешивании монтажа в конце воспроизведения, а OnCompleted — когда он полностью завершён
OnInterrupted вызывается, если другой монтаж перезаписывает данный монтаж, а OnCancelled — если способность или задача отменяются

@param TaskInstanceName Устанавливается, чтобы переопределить имя этой задачи для последующего обращения
@param MontageToPlay Монтаж для воспроизведения на персонаже
@param Rate Позволяет ускорить или замедлить воспроизведение монтажа
@param StartSection Если этот параметр не пуст, он определяет секцию монтажа, с которой следует начать воспроизведение
@param bStopWhenAbilityEnds Если true, то данный монтаж прерывается, если действие способности заканчивается нормальным образом. Воспроизведение всегда прекращается, когда действие способности отменяется явным образом
@param AnimRootMotionTranslationScale Позволяет изменить размер корневого движения; если установить 0, оно будет полностью заблокировано
@param StartTimeSeconds Смещение времени начала монтажа; это значение переопределяется параметром StartSection, если он также установлен

`` /Script/GameplayAbilities.AbilityTask_PlayAnimAndWait:CreatePlayAnimAndWaitProxy ``

## `` AbilityTask_PlayMontageAndWait:CreatePlayMontageAndWaitProxy ``

Запускает воспроизведение монтажа анимации на акторе аватара и ожидает его завершения
Если параметр StopWhenAbilityEnds имеет значение true, этот монтаж прерывается, если действие способности заканчивается нормальным образом. Воспроизведение всегда останавливается, когда действие способности отменяется явным образом.
При нормальном выполнении метод OnBlendOut вызывается при смешивании монтажа в конце воспроизведения, а OnCompleted — когда он полностью завершён
OnInterrupted вызывается, если другой монтаж перезаписывает данный монтаж, а OnCancelled — если способность или задача отменяются

@param TaskInstanceName Устанавливается, чтобы переопределить имя этой задачи для последующего обращения
@param MontageToPlay Монтаж для воспроизведения на персонаже
@param Rate Позволяет ускорить или замедлить воспроизведение монтажа
@param StartSection Если этот параметр не пуст, он определяет секцию монтажа, с которой следует начать воспроизведение
@param bStopWhenAbilityEnds Если true, то данный монтаж прерывается, если действие способности заканчивается нормальным образом. Воспроизведение всегда прекращается, когда действие способности отменяется явным образом
@param AnimRootMotionTranslationScale Позволяет изменить размер корневого движения; если установить 0, оно будет полностью заблокировано
@param StartTimeSeconds Смещение времени начала монтажа; это значение переопределяется параметром StartSection, если он также установлен
@param bAllowInterruptAfterBlendOut Если true, вы можете получить OnInterrupted после возникновения OnBlendOut (в противном случае при прерывании не возникнет OnInterrupted, но вы не получите OnComplete).

`` /Script/GameplayAbilities.AbilityTask_PlayMontageAndWait:CreatePlayMontageAndWaitProxy ``

## `` AbilityTask_PlayMontageAndWait:OnGameplayAbilityCancelled ``

Функция обратного вызова на случай отмены ответственной игровой способности

`` /Script/GameplayAbilities.AbilityTask_PlayMontageAndWait:OnGameplayAbilityCancelled ``

## `` AbilityTask_Repeat:RepeatAction ``

Запуск задачи повтора действия или набора действий.

`` /Script/GameplayAbilities.AbilityTask_Repeat:RepeatAction ``

## `` AbilityTask_SpawnActor:SpawnActor ``

Создать новый актор в сетевом центре (на сервере)

`` /Script/GameplayAbilities.AbilityTask_SpawnActor:SpawnActor ``

## `` AbilityTask_StartAbilityState:StartAbilityState ``

Запускает новое состояние способности.

@param StateName Название состояния.
@param bEndCurrentState Если true, все другие активные состояния способности будут завершены.

`` /Script/GameplayAbilities.AbilityTask_StartAbilityState:StartAbilityState ``

## `` AbilityTask_VisualizeTargeting:VisualizeTargeting ``

Создаёт целевого актора и использует его для визуализации.

`` /Script/GameplayAbilities.AbilityTask_VisualizeTargeting:VisualizeTargeting ``

## `` AbilityTask_VisualizeTargeting:VisualizeTargetingUsingActor ``

Визуализировать цель с использованием указанного целевого актора.

`` /Script/GameplayAbilities.AbilityTask_VisualizeTargeting:VisualizeTargetingUsingActor ``

## `` AbilityTask_WaitAbilityActivate:WaitForAbilityActivate ``

Дождаться активации новой способности (того же или другого типа). Будут учитываться только способности на основе ввода, если для IncludeTriggeredAbilities не установлено значение true.

`` /Script/GameplayAbilities.AbilityTask_WaitAbilityActivate:WaitForAbilityActivate ``

## `` AbilityTask_WaitAbilityActivate:WaitForAbilityActivateWithTagRequirements ``

Дождаться активации новой способности (того же или другого типа). Будут учитываться только способности на основе ввода, если для IncludeTriggeredAbilities не установлено значение true. Использует структуру требований к тегам для фильтрации способностей.

`` /Script/GameplayAbilities.AbilityTask_WaitAbilityActivate:WaitForAbilityActivateWithTagRequirements ``

## `` AbilityTask_WaitAbilityActivate:WaitForAbilityActivate_Query ``

Дождаться активации новой способности (того же или другого типа). Будут учитываться только способности на основе ввода, если для IncludeTriggeredAbilities не установлено значение true.

`` /Script/GameplayAbilities.AbilityTask_WaitAbilityActivate:WaitForAbilityActivate_Query ``

## `` AbilityTask_WaitAbilityCommit:WaitForAbilityCommit ``

Дождаться фиксации новой способности (того же или другого типа).

`` /Script/GameplayAbilities.AbilityTask_WaitAbilityCommit:WaitForAbilityCommit ``

## `` AbilityTask_WaitAttributeChange:WaitForAttributeChange ``

Дождаться изменения атрибута.

`` /Script/GameplayAbilities.AbilityTask_WaitAttributeChange:WaitForAttributeChange ``

## `` AbilityTask_WaitAttributeChange:WaitForAttributeChangeWithComparison ``

Дождаться изменения атрибута для прохождения заданного теста.

`` /Script/GameplayAbilities.AbilityTask_WaitAttributeChange:WaitForAttributeChangeWithComparison ``

## `` AbilityTask_WaitAttributeChangeRatioThreshold:WaitForAttributeChangeRatioThreshold ``

Ожидание изменения отношения атрибута в пределах порога сравнения.

`` /Script/GameplayAbilities.AbilityTask_WaitAttributeChangeRatioThreshold:WaitForAttributeChangeRatioThreshold ``

## `` AbilityTask_WaitAttributeChangeThreshold:WaitForAttributeChangeThreshold ``

Ожидание изменения атрибута в пределах порога сравнения.

`` /Script/GameplayAbilities.AbilityTask_WaitAttributeChangeThreshold:WaitForAttributeChangeThreshold ``

## `` AbilityTask_WaitConfirm:WaitConfirm ``

Дождаться подтверждения сервера об использовании этой способности. Используется для управления пропусканием прогнозируемых частей способности

`` /Script/GameplayAbilities.AbilityTask_WaitConfirm:WaitConfirm ``

## `` AbilityTask_WaitDelay:WaitDelay ``

Ждать указанное время. Эта функция работает так же, как стандартный узел задержки.

`` /Script/GameplayAbilities.AbilityTask_WaitDelay:WaitDelay ``

## `` AbilityTask_WaitGameplayEffectApplied_Self:WaitGameplayEffectAppliedToSelf ``

Дождитесь, когда владелец *получит* эффект из заданного источника (источник тоже может быть владельцем!).

@param OwningAbility Способность, выполняющая эту задачу
@param SourceFilter Фильтр акторов, который ищет исходный актор, применяющий данный эффект, который нужно передать для запуска этой задачи
@param SourceTagRequirements Требования к тегу игрового процесса для исходного актора, который применяет этот эффект
@param TargetTagRequirements Требования к тегу игрового процесса для целевого актора, к которому применяется этот эффект (в данном случая — он сам)
@param AssetTagRequirements Требования к тегам ресурсов применённого эффекта: "Теги, принадлежащие этому эффекту" в классе эффекта игрового процесса
@param GrantedTagRequirements Требования к тегам, предоставляемым применяемым эффектом: "Предоставить теги целевому актору" в классе эффекта игрового процесса
@param TriggerOnce Если TriggerOnce имеет значение true, эта задача возвращает результат только один раз. В противном случае функция возвращает результат каждый раз, когда применяется отвечающий требованиям эффект в течение всего срока действия способности
@param OptionalExternalOwner Для выполнения этой задачи на другом объекте (не владельце способности) можно дополнительно использовать внешнего владельца. По умолчанию этот параметр можно оставить пустым.
@param ListenForPeriodicEffects Запускать или нет применяемый эффект через определённое количество тактов

`` /Script/GameplayAbilities.AbilityTask_WaitGameplayEffectApplied_Self:WaitGameplayEffectAppliedToSelf ``

## `` AbilityTask_WaitGameplayEffectApplied_Self:WaitGameplayEffectAppliedToSelf_Query ``

Дождитесь, когда владелец *получит* эффект из заданного источника (источник тоже может быть владельцем!).
В этой версии вместо FGameplayTagRequirements (более быстрого) используется FGameplayTagQuery (с расширенными возможностями).

@param OwningAbility Способность, выполняющая эту задачу
@param SourceFilter Фильтр акторов, который ищет исходный актор, применяющий данный эффект, который нужно передать для запуска этой задачи
@param SourceTagQuery Требования к тегу игрового процесса для исходного актора, который применяет этот эффект
@param TargetTagQuery Требования к тегу игрового процесса для целевого актора, к которому применяется этот эффект (в данном случая — он сам)
@param AssetTagQuery Требования к тегам ресурсов применённого эффекта: "Теги, принадлежащие этому эффекту" в классе эффекта игрового процесса
@param GrantedTagQuery Требования к тегам, предоставляемым применяемым эффектом: "Предоставить теги целевому актору" в классе эффекта игрового процесса
@param TriggerOnce Если TriggerOnce имеет значение true, эта задача возвращает результат только один раз. В противном случае функция возвращает результат каждый раз, когда применяется отвечающий требованиям эффект в течение всего срока действия способности
@param OptionalExternalOwner Для выполнения этой задачи на другом объекте (не владельце способности) можно дополнительно использовать внешнего владельца. По умолчанию этот параметр можно оставить пустым.
@param ListenForPeriodicEffects Запускать или нет применяемый эффект через определённое количество тактов

`` /Script/GameplayAbilities.AbilityTask_WaitGameplayEffectApplied_Self:WaitGameplayEffectAppliedToSelf_Query ``

## `` AbilityTask_WaitGameplayEffectApplied_Target:WaitGameplayEffectAppliedToTarget ``

Дождитесь, когда владелец (или внешний владелец) применит эффект к цели (целью может быть и владелец!).

@param OwningAbility Способность, выполняющая эту задачу
@param SourceFilter Фильтр акторов, который ищет исходный актор, применяющий данный эффект, который нужно передать для запуска этой задачи
@param SourceTagRequirements Требования к тегу игрового процесса для исходного актора, который применяет этот эффект
@param TargetTagRequirements Требования к тегу игрового процесса для целевого актора, к которому применяется этот эффект
@param AssetTagRequirements Требования к тегам ресурсов применённого эффекта: "Теги, принадлежащие этому эффекту" в классе эффекта игрового процесса.
@param GrantedTagRequirements Требования к тегам, предоставляемым применяемым эффектом: "Предоставить теги целевому актору" в классе эффекта игрового процесса.
@param TriggerOnce Если TriggerOnce имеет значение true, эта задача возвращает результат только один раз. В противном случае функция возвращает результат каждый раз, когда применяется отвечающий требованиям эффект в течение всего срока действия способности
@param OptionalExternalOwner Для выполнения этой задачи на другом объекте (не владельце способности) можно дополнительно использовать внешнего владельца. По умолчанию этот параметр можно оставить пустым.
@param ListenForPeriodicEffects Запускать или нет применяемый эффект через определённое количество тактов

`` /Script/GameplayAbilities.AbilityTask_WaitGameplayEffectApplied_Target:WaitGameplayEffectAppliedToTarget ``

## `` AbilityTask_WaitGameplayEffectApplied_Target:WaitGameplayEffectAppliedToTarget_Query ``

Дождитесь, когда владелец (или внешний владелец) применит эффект к цели (целью может быть и владелец!).
В этой версии вместо FGameplayTagRequirements (более быстрого) используется FGameplayTagQuery (с расширенными возможностями).

@param OwningAbility Способность, выполняющая эту задачу
@param SourceFilter Фильтр акторов, который ищет исходный актор, применяющий данный эффект, который нужно передать для запуска этой задачи
@param SourceTagQuery Требования к тегу игрового процесса для исходного актора, который применяет этот эффект
@param TargetTagQuery Требования к тегу игрового процесса для целевого актора, к которому применяется этот эффект
@param AssetTagQuery Требования к тегам ресурсов применённого эффекта: "Теги, принадлежащие этому эффекту" в классе эффекта игрового процесса
@param GrantedTagQuery Требования к тегам, предоставляемым применяемым эффектом: "Предоставить теги целевому актору" в классе эффекта игрового процесса
@param TriggerOnce Если TriggerOnce имеет значение true, эта задача возвращает результат только один раз. В противном случае функция возвращает результат каждый раз, когда применяется отвечающий требованиям эффект в течение всего срока действия способности
@param OptionalExternalOwner Для выполнения этой задачи на другом объекте (не владельце способности) можно дополнительно использовать внешнего владельца. По умолчанию этот параметр можно оставить пустым.
@param ListenForPeriodicEffects Запускать или нет применяемый эффект через определённое количество тактов

`` /Script/GameplayAbilities.AbilityTask_WaitGameplayEffectApplied_Target:WaitGameplayEffectAppliedToTarget_Query ``

## `` AbilityTask_WaitGameplayEffectBlockedImmunity:WaitGameplayEffectBlockedByImmunity ``

Отслеживает иммунитет к эффекту игрового процесса. По умолчанию это означает, что "герой заблокировал эффект игрового процесса из-за иммунитета". Установка OptionalExternalTarget позволяет отслеживать блокировку эффекта игрового процесса во внешней цели. Обратите внимание, что это работает только на сервере.

`` /Script/GameplayAbilities.AbilityTask_WaitGameplayEffectBlockedImmunity:WaitGameplayEffectBlockedByImmunity ``

## `` AbilityTask_WaitGameplayEffectRemoved:WaitForGameplayEffectRemoved ``

Дождаться удаления указанного игрового эффекта.

`` /Script/GameplayAbilities.AbilityTask_WaitGameplayEffectRemoved:WaitForGameplayEffectRemoved ``

## `` AbilityTask_WaitGameplayEffectStackChange:WaitForGameplayEffectStackChange ``

Дождаться удаления указанного игрового эффекта.

`` /Script/GameplayAbilities.AbilityTask_WaitGameplayEffectStackChange:WaitForGameplayEffectStackChange ``

## `` AbilityTask_WaitGameplayEvent:WaitGameplayEvent ``

Дождаться срабатывания события с указанным тегом игрового процесса. По умолчанию будет отслеживать владельца этой способности. Параметр OptionalExternalTarget можно настроить таким образом, чтобы он отслеживал изменения тегов другого актора
Функция продолжает отслеживание до тех пор, пока OnlyTriggerOnce = false
Если OnlyMatchExact = false, то срабатывание будет происходить для вложенных тегов

`` /Script/GameplayAbilities.AbilityTask_WaitGameplayEvent:WaitGameplayEvent ``

## `` AbilityTask_WaitGameplayTagAdded:WaitGameplayTagAdd ``

Дождаться добавления указанного тега игрового процесса. По умолчанию будет отслеживать владельца этой способности. Параметр OptionalExternalTarget можно настроить таким образом, чтобы он отслеживал изменения тегов другого актора.
Если в момент запуска этой задачи тег уже присутствует, она немедленно транслирует событие "Добавлено". Функция продолжает отслеживание до тех пор, пока OnlyTriggerOnce = false.

`` /Script/GameplayAbilities.AbilityTask_WaitGameplayTagAdded:WaitGameplayTagAdd ``

## `` AbilityTask_WaitGameplayTagCountChanged:WaitGameplayTagCountChange ``

Подождать до изменения заданного количества тегов игрового процесса. По умолчанию будет отслеживать владельца этой способности. Параметр OptionalExternalTarget можно настроить таким образом, чтобы он отслеживал изменения тегов другого актора.

`` /Script/GameplayAbilities.AbilityTask_WaitGameplayTagCountChanged:WaitGameplayTagCountChange ``

## `` AbilityTask_WaitGameplayTagQuery:UpdateTargetTags ``

Обновляет теги в контейнере тегов цели для подтверждения, что теги относятся к ASC цели.

`` /Script/GameplayAbilities.AbilityTask_WaitGameplayTagQuery:UpdateTargetTags ``

## `` AbilityTask_WaitGameplayTagQuery:WaitGameplayTagQuery ``

Дождаться момента, когда заданный запрос игрового тега примет значение true или false, в зависимости от TriggerCondition.
По умолчанию будет отслеживать владельца этой способности. Параметр OptionalExternalTarget можно настроить таким образом,
чтобы он отслеживал изменения тегов другого актора.  Если в момент запуска этой задачи тег уже удовлетворяет условию
TriggerCondition, она немедленно транслирует событие
"Активировано". Функция продолжает отслеживание до тех пор, пока bOnlyTriggerOnce = false.

`` /Script/GameplayAbilities.AbilityTask_WaitGameplayTagQuery:WaitGameplayTagQuery ``

## `` AbilityTask_WaitGameplayTagRemoved:WaitGameplayTagRemove ``

Дождаться удаления указанного тега игрового процесса. По умолчанию будет отслеживать владельца этой способности. Параметр OptionalExternalTarget можно настроить таким образом, чтобы он отслеживал изменения тегов другого актора.
Если в момент запуска этой задачи тег отсутствует, она немедленно транслирует событие "Удалено". Функция продолжает отслеживание до тех пор, пока OnlyTriggerOnce = false.

`` /Script/GameplayAbilities.AbilityTask_WaitGameplayTagRemoved:WaitGameplayTagRemove ``

## `` AbilityTask_WaitInputPress:WaitInputPress ``

Ожидается нажатие пользователем кнопки ввода для активации этой способности. Возвращает время ожидания этим узлом нажатия кнопки. Вернёт 0, если кнопка ввода уже была нажата.

`` /Script/GameplayAbilities.AbilityTask_WaitInputPress:WaitInputPress ``

## `` AbilityTask_WaitInputRelease:WaitInputRelease ``

Дождаться отпускания пользователем кнопки ввода для активации этой способности. Возвращает время с момента активации узла до отпускания кнопки. Вернёт 0, если кнопка ввода уже была отпущена.

`` /Script/GameplayAbilities.AbilityTask_WaitInputRelease:WaitInputRelease ``

## `` AbilityTask_WaitMovementModeChange:CreateWaitMovementModeChange ``

Дождаться изменения режима перемещения (например, приземления)

`` /Script/GameplayAbilities.AbilityTask_WaitMovementModeChange:CreateWaitMovementModeChange ``

## `` AbilityTask_WaitOverlap:WaitForOverlap ``

Дождаться возникновения наложения. Необходимо доработать, чтобы можно было указать требования к столкновениям в определённой игре

`` /Script/GameplayAbilities.AbilityTask_WaitOverlap:WaitForOverlap ``

## `` AbilityTask_WaitTargetData:WaitTargetData ``

Создаёт целевого актора и ждёт, пока он вернёт действительные данные, либо будет отменён.

`` /Script/GameplayAbilities.AbilityTask_WaitTargetData:WaitTargetData ``

## `` AbilityTask_WaitTargetData:WaitTargetDataUsingActor ``

Использует указанного целевого актора и ждёт, пока он вернёт действительные данные, либо будет отменён.

`` /Script/GameplayAbilities.AbilityTask_WaitTargetData:WaitTargetDataUsingActor ``

## `` AbilityTask_WaitVelocityChange:CreateWaitVelocityChange ``

Подождать, пока скорость компонента движения актора будет минимальной при проецировании в заданном направлении

`` /Script/GameplayAbilities.AbilityTask_WaitVelocityChange:CreateWaitVelocityChange ``

## `` GameplayAbility:BP_ApplyGameplayEffectToOwner ``

Применить эффект игрового процесса к владельцу этой способности

`` /Script/GameplayAbilities.GameplayAbility:BP_ApplyGameplayEffectToOwner ``

## `` GameplayAbility:BP_ApplyGameplayEffectToTarget ``

Применить эффект игрового процесса к цели

`` /Script/GameplayAbilities.GameplayAbility:BP_ApplyGameplayEffectToTarget ``

## `` GameplayAbility:BP_EditSpecValues ``

Изменение значений эффекта игрового процесса до их применения

`` /Script/GameplayAbilities.GameplayAbility:BP_EditSpecValues ``

## `` GameplayAbility:BP_RemoveGameplayEffectFromOwnerWithAssetTags ``

Удаляет GameplayEffects у владельца, если они совпадают с заданными тегами уровня ресурса

`` /Script/GameplayAbilities.GameplayAbility:BP_RemoveGameplayEffectFromOwnerWithAssetTags ``

## `` GameplayAbility:BP_RemoveGameplayEffectFromOwnerWithGrantedTags ``

Удаляет GameplayEffects у владельца, если они предоставляют заданные теги

`` /Script/GameplayAbilities.GameplayAbility:BP_RemoveGameplayEffectFromOwnerWithGrantedTags ``

## `` GameplayAbility:BP_RemoveGameplayEffectFromOwnerWithHandle ``

Удаляет GameplayEffect у владельца, если он совпадает с заданным дескриптором

`` /Script/GameplayAbilities.GameplayAbility:BP_RemoveGameplayEffectFromOwnerWithHandle ``

## `` GameplayAbility:CancelTaskByInstanceName ``

Добавить любую задачу с этим именем экземпляра в список на отмену (не завершение) в следующем кадре.  См. также EndTaskByInstanceName.

`` /Script/GameplayAbilities.GameplayAbility:CancelTaskByInstanceName ``

## `` GameplayAbility:ConfirmTaskByInstanceName ``

Находит все текущие активные задачи с именем InstanceName и подтверждает их. Значение зависит от конкретной задачи. По умолчанию ничего не делает, кроме как завершается, если bEndTask имеет значение true.

`` /Script/GameplayAbilities.GameplayAbility:ConfirmTaskByInstanceName ``

## `` GameplayAbility:EndAbilityState ``

Завершает активную задачу состояния способности с заданным названием. Если для названия установлено значение "Нет", все активные состояния будут завершены (в произвольном порядке).

`` /Script/GameplayAbilities.GameplayAbility:EndAbilityState ``

## `` GameplayAbility:EndTaskByInstanceName ``

Добавить любую задачу с этим названием экземпляра в список на завершение (не отмену) в следующем кадре.  Также см. CancelTaskByInstanceName.

`` /Script/GameplayAbilities.GameplayAbility:EndTaskByInstanceName ``

## `` GameplayAbility:GetAbilityLevel ``

Возвращает текущий уровень способности

`` /Script/GameplayAbilities.GameplayAbility:GetAbilityLevel ``

## `` GameplayAbility:GetAbilityLevel_BP ``

Возвращает текущий уровень способностей для способностей без экземпляров. Необходимо вызывать эту версию в таких контекстах!

`` /Script/GameplayAbilities.GameplayAbility:GetAbilityLevel_BP ``

## `` GameplayAbility:GetAbilitySystemComponentFromActorInfo ``

Возвращает элемент AbilitySystemComponent, активирующий эту способность

`` /Script/GameplayAbilities.GameplayAbility:GetAbilitySystemComponentFromActorInfo ``

## `` GameplayAbility:GetActorInfo ``

Возвращает сведения об акторе, связанные с этой способностью, содержит кэшированные указатели на полезные объекты

`` /Script/GameplayAbilities.GameplayAbility:GetActorInfo ``

## `` GameplayAbility:GetAvatarActorFromActorInfo ``

Возвращает физический актор, выполняющий эту способность. Может иметь значение null

`` /Script/GameplayAbilities.GameplayAbility:GetAvatarActorFromActorInfo ``

## `` GameplayAbility:GetContextFromOwner ``

Генерирует GameplayEffectContextHandle из владельца и (необязательно) TargetData.

`` /Script/GameplayAbilities.GameplayAbility:GetContextFromOwner ``

## `` GameplayAbility:GetCooldownTimeRemaining ``

Возвращает время в секундах, оставшееся в текущем активном восстановлении.

`` /Script/GameplayAbilities.GameplayAbility:GetCooldownTimeRemaining ``

## `` GameplayAbility:GetCurrentMontage ``

Возвращает воспроизводимый в данный момент монтаж для этой способности, если таковой имеется

`` /Script/GameplayAbilities.GameplayAbility:GetCurrentMontage ``

## `` GameplayAbility:GetCurrentSourceObject ``

Получает элемент SourceObject, связанный с этой способностью. Может быть вызван только с помощью способностей экземпляров.

`` /Script/GameplayAbilities.GameplayAbility:GetCurrentSourceObject ``

## `` GameplayAbility:GetGrantedByEffectContext ``

Извлекает EffectContext из GameplayEffect, который предоставил эту способность. Может вызываться только для способностей с экземплярами.

`` /Script/GameplayAbilities.GameplayAbility:GetGrantedByEffectContext ``

## `` GameplayAbility:GetOwningActorFromActorInfo ``

Возвращает владеющий этим способом актор, который может не иметь физического расположения

`` /Script/GameplayAbilities.GameplayAbility:GetOwningActorFromActorInfo ``

## `` GameplayAbility:GetOwningComponentFromActorInfo ``

Удобный метод получения компонента скелетной сетки для способностей — полезен для способностей прицеливания

`` /Script/GameplayAbilities.GameplayAbility:GetOwningComponentFromActorInfo ``

## `` GameplayAbility:GetSourceObject_BP ``

Получает элемент SourceObject, связанный с этой способностью. Вызывается для способностей без экземпляров

`` /Script/GameplayAbilities.GameplayAbility:GetSourceObject_BP ``

## `` GameplayAbility:InvalidateClientPredictionKey ``

Делает недействительным текущий прогнозный опорный кадр. Эту функцию следует использовать в случаях, когда есть действительный интервал прогнозирования, но сервер выполняет логику, которую может выполнить только он, и после этого выполняет действие, которое клиент мог бы спрогнозировать (если бы клиент мог до этого выполнить код, предназначенный только для сервера).
Эта функция возвращает результат немедленно и не имеет других побочных эффектов, кроме очистки текущего прогнозного опорного кадра.

`` /Script/GameplayAbilities.GameplayAbility:InvalidateClientPredictionKey ``

## `` GameplayAbility:IsLocallyControlled ``

True, если ответственный актор контролируется локально, а также true в одиночной игре

`` /Script/GameplayAbilities.GameplayAbility:IsLocallyControlled ``

## `` GameplayAbility:K2_ActivateAbility ``

Основная функция, определяющая действие способности.
 - Дочерние классы будут стремиться переопределить её
 - В этом графе функций необходимо вызывать CommitAbility
 - В этом графе функций необходимо вызывать EndAbility

 Скрытые и асинхронные действия в этом графе допустимы. Обратите внимание, что требования к вызовам Commit и EndAbility относятся к графу K2_ActivateAbility.
 В C++ вызов K2_ActivateAbility() можно выполнить без вызова CommitAbility или EndAbility. Однако предполагается, что это
 произойдёт только при наличии ожидающих скрытых или асинхронных действий. Когда логика K2_ActivateAbility завершается, ожидается, что будут произведены вызовы Commit/End.

`` /Script/GameplayAbilities.GameplayAbility:K2_ActivateAbility ``

## `` GameplayAbility:K2_AddGameplayCue ``

Добавляет постоянную игровую звуковую схему владельцу способности. При необходимости удаляется, если способность завершается

`` /Script/GameplayAbilities.GameplayAbility:K2_AddGameplayCue ``

## `` GameplayAbility:K2_AddGameplayCueWithParams ``

Добавляет постоянную игровую звуковую схему владельцу способности. При необходимости удаляется, если способность завершается

`` /Script/GameplayAbilities.GameplayAbility:K2_AddGameplayCueWithParams ``

## `` GameplayAbility:K2_ApplyGameplayEffectSpecToOwner ``

Применить ранее созданную спецификацию эффекта игрового процесса к владельцу этой способности

`` /Script/GameplayAbilities.GameplayAbility:K2_ApplyGameplayEffectSpecToOwner ``

## `` GameplayAbility:K2_ApplyGameplayEffectSpecToTarget ``

Применить ранее созданную спецификацию эффекта игрового процесса к цели

`` /Script/GameplayAbilities.GameplayAbility:K2_ApplyGameplayEffectSpecToTarget ``

## `` GameplayAbility:K2_CanActivateAbility ``

Возвращает значение true, если эту способность можно активировать прямо сейчас. Не имеет побочных эффектов

`` /Script/GameplayAbilities.GameplayAbility:K2_CanActivateAbility ``

## `` GameplayAbility:K2_CancelAbility ``

Вызов из схемы для естественной отмены способности

`` /Script/GameplayAbilities.GameplayAbility:K2_CancelAbility ``

## `` GameplayAbility:K2_CheckAbilityCooldown ``

Проверяет время восстановления способности, но не применяет его.

`` /Script/GameplayAbilities.GameplayAbility:K2_CheckAbilityCooldown ``

## `` GameplayAbility:K2_CheckAbilityCost ``

Проверяет стоимость способности, но не применяет её.

`` /Script/GameplayAbilities.GameplayAbility:K2_CheckAbilityCost ``

## `` GameplayAbility:K2_CommitAbility ``

Пытается подтвердить способность (тратить ресурсы и т. д.). Последняя возможность неудачи. Дочерние классы, переопределяющие ActivateAbility, должны выполнять вызов самостоятельно!

`` /Script/GameplayAbilities.GameplayAbility:K2_CommitAbility ``

## `` GameplayAbility:K2_CommitAbilityCooldown ``

Пытается зафиксировать только восстановление способности. Если для BroadcastCommitEvent установлено значение true, будет транслироваться событие фиксации, которое прослушивают такие задачи, как WaitAbilityCommit.

`` /Script/GameplayAbilities.GameplayAbility:K2_CommitAbilityCooldown ``

## `` GameplayAbility:K2_CommitAbilityCost ``

Пытается зафиксировать только объём памяти, затрачиваемый на способность. Если для BroadcastCommitEvent установлено значение true, будет транслироваться событие фиксации, которое прослушивают такие задачи, как WaitAbilityCommit.

`` /Script/GameplayAbilities.GameplayAbility:K2_CommitAbilityCost ``

## `` GameplayAbility:K2_CommitExecute ``

Событие схемы, вызванное из CommitAbility

`` /Script/GameplayAbilities.GameplayAbility:K2_CommitExecute ``

## `` GameplayAbility:K2_EndAbility ``

Вызывается из схем для принудительного завершения способности без её отмены. Будет копировать конечную способность на клиент или сервер без прерывания задач

`` /Script/GameplayAbilities.GameplayAbility:K2_EndAbility ``

## `` GameplayAbility:K2_EndAbilityLocally ``

Вызов из схем для естественного завершения способности. При этом будут завершены только локальные спрогнозированные способности, позволяя реализовать естественное завершение на клиенте или сервере

`` /Script/GameplayAbilities.GameplayAbility:K2_EndAbilityLocally ``

## `` GameplayAbility:K2_ExecuteGameplayCue ``

Вызвать игровую звуковую схему у владельца способности

`` /Script/GameplayAbilities.GameplayAbility:K2_ExecuteGameplayCue ``

## `` GameplayAbility:K2_ExecuteGameplayCueWithParams ``

Вызвать игровую звуковую схему у владельца способности с дополнительными параметрами

`` /Script/GameplayAbilities.GameplayAbility:K2_ExecuteGameplayCueWithParams ``

## `` GameplayAbility:K2_OnEndAbility ``

Событие схемы; вызывается, если способность завершается нормально или аномально

`` /Script/GameplayAbilities.GameplayAbility:K2_OnEndAbility ``

## `` GameplayAbility:K2_RemoveGameplayCue ``

Удаляет постоянную игровую звуковую схему от владельца способности

`` /Script/GameplayAbilities.GameplayAbility:K2_RemoveGameplayCue ``

## `` GameplayAbility:K2_ShouldAbilityRespondToEvent ``

Возвращает значение true, если эту способность можно активировать прямо сейчас. Не имеет побочных эффектов

`` /Script/GameplayAbilities.GameplayAbility:K2_ShouldAbilityRespondToEvent ``

## `` GameplayAbility:MakeOutgoingGameplayEffectSpec ``

Удобный метод способностей для получения характеристик исходящих эффектов игровых процессов (например, для перехода к снарядам, которые будут применяться к тому, в кого они попадают)

`` /Script/GameplayAbilities.GameplayAbility:MakeOutgoingGameplayEffectSpec ``

## `` GameplayAbility:MakeTargetLocationInfoFromOwnerActor ``

Создаёт целевое расположение, в котором находится аватар владельца

`` /Script/GameplayAbilities.GameplayAbility:MakeTargetLocationInfoFromOwnerActor ``

## `` GameplayAbility:MakeTargetLocationInfoFromOwnerSkeletalMeshComponent ``

Создаёт целевое расположение от держателя на скелетной сетке аватара владельца

`` /Script/GameplayAbilities.GameplayAbility:MakeTargetLocationInfoFromOwnerSkeletalMeshComponent ``

## `` GameplayAbility:MontageJumpToSection ``

Сразу переводит активный монтаж к фрагменту

`` /Script/GameplayAbilities.GameplayAbility:MontageJumpToSection ``

## `` GameplayAbility:MontageSetNextSectionName ``

Задаёт ожидающий фрагмент на активном монтаже

`` /Script/GameplayAbilities.GameplayAbility:MontageSetNextSectionName ``

## `` GameplayAbility:MontageStop ``

Остановить текущий монтаж анимации.

@param OverrideBlendTime Если значение больше или равно 0, будет переопределять параметр BlendOutTime для экземпляра AnimMontage

`` /Script/GameplayAbilities.GameplayAbility:MontageStop ``

## `` GameplayAbility:RemoveGrantedByEffect ``

Удаляет GameplayEffect, предоставивший эту способность. Может вызываться только для способностей с экземплярами.

`` /Script/GameplayAbilities.GameplayAbility:RemoveGrantedByEffect ``

## `` GameplayAbility:SendGameplayEvent ``

Отправляет событие игрового процесса, а также создаёт окно предсказания

`` /Script/GameplayAbilities.GameplayAbility:SendGameplayEvent ``

## `` GameplayAbility:SetCanBeCanceled ``

Устанавливает, должна ли способность игнорировать запросы отмены. Действительно только для экземпляров способностей

`` /Script/GameplayAbilities.GameplayAbility:SetCanBeCanceled ``

## `` GameplayAbility:SetShouldBlockOtherAbilities ``

Определяет, включены или отключены флаги блокировки возможностей. Допустимо только для экземпляров способностей

`` /Script/GameplayAbilities.GameplayAbility:SetShouldBlockOtherAbilities ``

## `` GameplayAbilityTargetActor:CancelTargeting ``

Внешний код предписывает \'всё остановить и просто забыть об этом\'

`` /Script/GameplayAbilities.GameplayAbilityTargetActor:CancelTargeting ``

## `` GameplayAbilityTargetActor:ConfirmTargeting ``

Внешний код предписывает \'остановиться и просто дать мне то, что у тебя есть\'. Возвращает true, если способность это принимает и может быть забыта.

`` /Script/GameplayAbilities.GameplayAbilityTargetActor:ConfirmTargeting ``

## `` GameplayAbilityWorldReticle:OnTargetingAnActor ``

Вызывается при изменении значения bIsTargetAnActor.

`` /Script/GameplayAbilities.GameplayAbilityWorldReticle:OnTargetingAnActor ``

## `` GameplayAbilityWorldReticle:OnValidTargetChanged ``

Вызывается всякий раз, когда изменяется значение bIsTargetValid.

`` /Script/GameplayAbilities.GameplayAbilityWorldReticle:OnValidTargetChanged ``

## `` GameplayCueFunctionLibrary:AddGameplayCueOnActor ``

Вызвать добавленное событие для игровой звуковой схемы на целевом акторе. Необходимо сопровождать вызовом RemoveGameplayCueOnActor.
* Если у актора есть система способностей, событие будет вызвано только в администрации и будет реплицировано.
* Если у актора нет системы способностей, событие будет вызвано только локально.

`` /Script/GameplayAbilities.GameplayCueFunctionLibrary:AddGameplayCueOnActor ``

## `` GameplayCueFunctionLibrary:ExecuteGameplayCueOnActor ``

Вызвать одноразовое "мгновенное" событие выполнения для игровой звуковой схемы в целевом акторе.
* Если у актора есть система способностей, событие будет вызвано только в полномочиях и будет реплицировано.
* Если у актора нет системы способностей, событие будет вызвано только локально.

`` /Script/GameplayAbilities.GameplayCueFunctionLibrary:ExecuteGameplayCueOnActor ``

## `` GameplayCueFunctionLibrary:MakeGameplayCueParametersFromHitResult ``

Создаёт параметры игровой звуковой схемы с использованием данных результата столкновения.

`` /Script/GameplayAbilities.GameplayCueFunctionLibrary:MakeGameplayCueParametersFromHitResult ``

## `` GameplayCueFunctionLibrary:RemoveGameplayCueOnActor ``

Вызвать удалённое событие для игровой звуковой схемы на целевом акторе. Функция должна использоваться совместно с RemoveGameplayCueOnActor.
* Если у актора есть система способностей, событие будет вызвано только в администрации и будет реплицировано.
* Если у актора нет системы способностей, событие будет вызвано только локально.

`` /Script/GameplayAbilities.GameplayCueFunctionLibrary:RemoveGameplayCueOnActor ``

## `` GameplayCueInterface:BlueprintCustomHandler ``

Внутренняя функция для сопоставления функций UFunction непосредственно с тегами GameplayCue

`` /Script/GameplayAbilities.GameplayCueInterface:BlueprintCustomHandler ``

## `` GameplayCueInterface:ForwardGameplayCueToParent ``

Вызывать из события обработчика звуковой схемы, чтобы продолжить поиск дополнительных, более общих обработчиков. Вызывается из библиотеки схем системы способностей

`` /Script/GameplayAbilities.GameplayCueInterface:ForwardGameplayCueToParent ``

## `` GameplayCueNotify_Actor:K2_EndGameplayCue ``

Завершает игровую звуковую схему: либо уничтожая её, либо перерабатывая. Необходимо вызывать этот параметр вручную, только если не используется bAutoDestroyOnRemove/AutoDestroyDelay

`` /Script/GameplayAbilities.GameplayCueNotify_Actor:K2_EndGameplayCue ``

## `` GameplayCueNotify_Actor:K2_HandleGameplayCue ``

Типовое событие графа событий, которое будет вызываться для каждого типа событий

`` /Script/GameplayAbilities.GameplayCueNotify_Actor:K2_HandleGameplayCue ``

## `` GameplayCueNotify_Actor:OnActive ``

Вызывается при первой активации GameplayCue с указанной длительностью, вызывается только в том случае, если клиент отслеживал активацию

`` /Script/GameplayAbilities.GameplayCueNotify_Actor:OnActive ``

## `` GameplayCueNotify_Actor:OnExecute ``

Вызывается, если выполняется GameplayCue, используется для мгновенных эффектов или периодических тактов

`` /Script/GameplayAbilities.GameplayCueNotify_Actor:OnExecute ``

## `` GameplayCueNotify_Actor:OnRemove ``

Вызывается при удалении GameplayCue с указанной длительностью

`` /Script/GameplayAbilities.GameplayCueNotify_Actor:OnRemove ``

## `` GameplayCueNotify_Actor:WhileActive ``

Вызывается при первом появлении GameplayCue в активном статусе с указанной длительностью, даже если фактическое применение не произошло (объединение не завершено и т. д.)

`` /Script/GameplayAbilities.GameplayCueNotify_Actor:WhileActive ``

## `` GameplayCueNotify_Static:K2_HandleGameplayCue ``

Типовое событие графа событий, которое будет вызываться для каждого типа событий

`` /Script/GameplayAbilities.GameplayCueNotify_Static:K2_HandleGameplayCue ``

## `` GameplayCueNotify_Static:OnActive ``

Вызывается при первой активации GameplayCue с указанной длительностью, вызывается только в том случае, если клиент отслеживал активацию

`` /Script/GameplayAbilities.GameplayCueNotify_Static:OnActive ``

## `` GameplayCueNotify_Static:OnExecute ``

Вызывается, если выполняется GameplayCue, используется для мгновенных эффектов или периодических тактов

`` /Script/GameplayAbilities.GameplayCueNotify_Static:OnExecute ``

## `` GameplayCueNotify_Static:OnRemove ``

Вызывается при удалении GameplayCue с указанной длительностью

`` /Script/GameplayAbilities.GameplayCueNotify_Static:OnRemove ``

## `` GameplayCueNotify_Static:WhileActive ``

Вызывается при первом появлении GameplayCue в активном статусе с указанной длительностью, даже если фактическое применение не произошло (объединение не завершено и т. д.)

`` /Script/GameplayAbilities.GameplayCueNotify_Static:WhileActive ``

## `` GameplayEffectCustomApplicationRequirement:CanApplyGameplayEffect ``

Возвращает сведения о необходимости применять эффект игрового процесса

`` /Script/GameplayAbilities.GameplayEffectCustomApplicationRequirement:CanApplyGameplayEffect ``

## `` GameplayEffectExecutionCalculation:Execute ``

Вызывается всякий раз при выполнении соответствующего игрового эффекта. Разрешено делать практически всё, включая создание новых
модификаторов для мгновенного выполнения.

@note: исходные подклассы должны переопределять автоматически созданную функцию Execute_Implementation, а НЕ эту.

@param ExecutionParams               Параметры для расчёта настраиваемого выполнения
@param OutExecutionOutput    [OUT] Выходные данные, которые вносятся при выполнении, с подробным описанием дальнейшего поведения или результатов выполнения

`` /Script/GameplayAbilities.GameplayEffectExecutionCalculation:Execute ``

## `` GameplayModMagnitudeCalculation:CalculateBaseMagnitude ``

Рассчитать базовую величину модификатора эффекта игрового процесса с учётом указанных характеристик. Определение характеристик владельца по-прежнему может изменять это базовое значение
с помощью коэффициентов и операций сложения до или после умножения. подробнее см. в FCustomCalculationBasedFloat::CalculateMagnitude.

@param Spec  Характеристика эффекта игрового процесса, с помощью которой выполняется вычисление величины

@return Рассчитанная величина модификатора

`` /Script/GameplayAbilities.GameplayModMagnitudeCalculation:CalculateBaseMagnitude ``

## `` GameplayModMagnitudeCalculation:GetSetByCallerMagnitudeByName ``

Извлекает величину, заданную вызывающей функцией, из характеристики эффекта игрового процесса

@param EffectSpec Характеристика эффекта игрового процесса для получения информации
@param MagnitudeName Запрашиваемое название эффекта

@return Значение величины, если оно найдено, в противном случае — ноль

`` /Script/GameplayAbilities.GameplayModMagnitudeCalculation:GetSetByCallerMagnitudeByName ``

## `` GameplayModMagnitudeCalculation:GetSetByCallerMagnitudeByTag ``

Извлекает величину, заданную вызывающей функцией, из характеристики эффекта игрового процесса

@param EffectSpec Характеристика эффекта игрового процесса для получения информации
@param Tag Запрашиваемый тег эффекта

@return Значение величины, если оно найдено, в противном случае — ноль

`` /Script/GameplayAbilities.GameplayModMagnitudeCalculation:GetSetByCallerMagnitudeByTag ``

## `` GameplayModMagnitudeCalculation:GetSourceActorTags ``

Возвращает теги исходного актора из характеристики эффекта игрового процесса

@param EffectSpec Характеристика эффекта игрового процесса как источник информации

@return Контейнер тегов игрового процесса, содержащий скопированные теги. Контейнер будет пуст при отсутствии захваченных тегов источника.

`` /Script/GameplayAbilities.GameplayModMagnitudeCalculation:GetSourceActorTags ``

## `` GameplayModMagnitudeCalculation:GetSourceAggregatedTags ``

Копирует и возвращает агрегированные теги источника из характеристики эффекта игрового процесса.

@param EffectSpec Характеристика эффекта игрового процесса как источник информации

@return Контейнер тегов игрового процесса, содержащий скопированные теги. Контейнер будет пуст при отсутствии захваченных тегов источника.

`` /Script/GameplayAbilities.GameplayModMagnitudeCalculation:GetSourceAggregatedTags ``

## `` GameplayModMagnitudeCalculation:GetSourceSpecTags ``

Возвращает теги характеристики источника из характеристики эффекта игрового процесса

@param EffectSpec Характеристика эффекта игрового процесса как источник информации

@return Контейнер тегов игрового процесса, содержащий скопированные теги. Контейнер будет пуст при отсутствии захваченных тегов источника.

`` /Script/GameplayAbilities.GameplayModMagnitudeCalculation:GetSourceSpecTags ``

## `` GameplayModMagnitudeCalculation:GetTargetActorTags ``

Возвращает теги целевого актора из характеристики эффекта игрового процесса.
Функция полезна для расчётов величины модификатора

@param EffectSpec Характеристика эффекта игрового процесса для получения информации

@return Контейнер тегов игрового процесса, содержащий скопированные теги. Контейнер будет пуст при отсутствии захваченных тегов источника.

`` /Script/GameplayAbilities.GameplayModMagnitudeCalculation:GetTargetActorTags ``

## `` GameplayModMagnitudeCalculation:GetTargetAggregatedTags ``

Копирует и возвращает накопленные теги цели из характеристики эффекта игрового процесса

@param EffectSpec Характеристика эффекта игрового процесса, являющаяся источником информации

@return Контейнер тегов игрового процесса, содержащий скопированные теги. Контейнер будет пуст при отсутствии захваченных тегов источника.

`` /Script/GameplayAbilities.GameplayModMagnitudeCalculation:GetTargetAggregatedTags ``

## `` GameplayModMagnitudeCalculation:GetTargetSpecTags ``

Возвращает теги целевой характеристики из характеристики эффекта игрового процесса
Функция полезна для расчётов величины модификатора

@param EffectSpec Характеристика эффекта игрового процесса для получения информации

@return Контейнер тегов игрового процесса, содержащий скопированные теги. Контейнер будет пуст при отсутствии захваченных тегов источника.

`` /Script/GameplayAbilities.GameplayModMagnitudeCalculation:GetTargetSpecTags ``

## `` GameplayModMagnitudeCalculation:K2_GetCapturedAttributeMagnitude ``

Получает захваченное значение величины для заданного атрибута
Для корректной работы атрибут необходимо добавить в массив соответствующих атрибутов для захвата

@param EffectSpec Характеристика игрового эффекта для получения информации
@param Attribute Запрашиваемый атрибут

@return Значение величины, если оно найдено, в противном случае — ноль

`` /Script/GameplayAbilities.GameplayModMagnitudeCalculation:K2_GetCapturedAttributeMagnitude ``

## `` MovieSceneGameplayCueTrack:SetSequencerTrackHandler ``

Переопределить функцию по умолчанию для вызова игровых звуковых схем из дорожек Sequencer

`` /Script/GameplayAbilities.MovieSceneGameplayCueTrack:SetSequencerTrackHandler ``

