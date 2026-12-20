# GameplayTags

[Все модули](README.md)

## `` BlueprintGameplayTagLibrary:AddGameplayTag ``

Добавляет одиночный тег в контейнер тегов

@param InOutTagContainer             Контейнер, который также будет добавлен.
@param Tag                                   Добавляемый в контейнер тег

Результат — `` void ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagContainer `` | `` FGameplayTagContainer `` | out, reference | — |
| `` Tag `` | `` FGameplayTag `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:AddGameplayTag ``

## `` BlueprintGameplayTagLibrary:AppendGameplayTagContainers ``

Добавляет все теги в InTagContainer для InOutTagContainer

@param InOutTagContainer             Контейнер, который также будет добавлен.
@param InTagContainer                Добавляемый контейнер.

Результат — `` void ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOutTagContainer `` | `` FGameplayTagContainer `` | out, reference | — |
| `` InTagContainer `` | `` FGameplayTagContainer `` | out, reference, const | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:AppendGameplayTagContainers ``

## `` BlueprintGameplayTagLibrary:BreakGameplayTagContainer ``

Разбивает контейнер тегов на явный массив тегов

Результат — `` void ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GameplayTagContainer `` | `` FGameplayTagContainer `` | out, reference, const | — |
| `` GameplayTags `` | `` TArray<FGameplayTag> `` | out | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:BreakGameplayTagContainer ``

## `` BlueprintGameplayTagLibrary:Conv_ObjectToGameplayTagAssetInterface ``

Преобразует UObject в GameplayTagAssetInterface. Эта специализированная функция автоматической передачи существует для того, чтобы мы могли автоматически преобразовывать функции-составляющие GameplayTagAssetInterface в статичные функции схемы с помощью перенаправлений.

Результат — `` TScriptInterface<IGameplayTagAssetInterface> ``.

Категория — Utilities|Casting.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InObject `` | `` UObject* `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:Conv_ObjectToGameplayTagAssetInterface ``

## `` BlueprintGameplayTagLibrary:DoesContainerMatchTagQuery ``

Проверить соответствие указанного контейнера тегов заданному запросу тега

@param TagContainer                  Контейнер, который нужно проверить на соответствие всем тегам в другом контейнере
@param TagQuery                              Запрос для сопоставления

@return Возвращает true, если контейнер соответствует запросу, в противном случае false.

Результат — `` bool ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagContainer `` | `` FGameplayTagContainer `` | out, reference, const | — |
| `` TagQuery `` | `` FGameplayTagQuery `` | out, reference, const | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:DoesContainerMatchTagQuery ``

## `` BlueprintGameplayTagLibrary:DoesTagAssetInterfaceHaveTag ``

Проверить, имеется ли в указанном контейнере указанный тег, посредством сравнения с типом указанного тега

@param TagContainerInterface         Интерфейс контейнера тегов
@param Tag                                           Тег, наличие которого проверяется в контейнере

@return True, если в контейнере имеется указанный тег, иначе — false

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagContainerInterface `` | `` TScriptInterface<IGameplayTagAssetInterface> `` | — | — |
| `` Tag `` | `` FGameplayTag `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:DoesTagAssetInterfaceHaveTag ``

## `` BlueprintGameplayTagLibrary:EqualEqual_GameplayTag ``

Возвращает "true", если значения равны (А==В)

Результат — `` bool ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` A `` | `` FGameplayTag `` | — | — |
| `` B `` | `` FGameplayTag `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:EqualEqual_GameplayTag ``

## `` BlueprintGameplayTagLibrary:EqualEqual_GameplayTagContainer ``

Возвращает "true", если значения равны (А==В)

Результат — `` bool ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` A `` | `` FGameplayTagContainer `` | out, reference, const | — |
| `` B `` | `` FGameplayTagContainer `` | out, reference, const | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:EqualEqual_GameplayTagContainer ``

## `` BlueprintGameplayTagLibrary:Filter ``

Возвращает отфильтрованную версию этого контейнера, возвращает все теги, которые совпадают с любым из тегов в OtherContainer

@param OtherContainer                Контейнер, по которому выполняется фильтрация
@param bExactMatch                   Если установлено значение true, тег должен присутствовать именно в таком виде; если установлено значение false, TagContainer будет включать родительские теги при сопоставлении

@return Возвращает FGameplayTagContainer с отфильтрованными тегами

Результат — `` FGameplayTagContainer ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagContainer `` | `` FGameplayTagContainer `` | out, reference, const | — |
| `` OtherContainer `` | `` FGameplayTagContainer `` | out, reference, const | — |
| `` bExactMatch `` | `` bool `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:Filter ``

## `` BlueprintGameplayTagLibrary:GetAllActorsOfClassMatchingTagQuery ``

Получить массив всех акторов указанного класса (или подкласса этого класса), соответствующего указанному запросу тегов игрового процесса.

@param ActorClass                    Класс доставляемых акторов
@param GameplayTagQuery              Запрос для совпадения

Результат — `` void ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` ActorClass `` | `` TSubclassOf<AActor> `` | — | — |
| `` GameplayTagQuery `` | `` FGameplayTagQuery `` | out, reference, const | — |
| `` OutActors `` | `` TArray<AActor*> `` | out | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:GetAllActorsOfClassMatchingTagQuery ``

## `` BlueprintGameplayTagLibrary:GetDebugStringFromGameplayTag ``

Возвращает представление тега игрового процесса в виде FString для отладки.

@param GameplayTag   Тег, из которого нужно получить строку отладки.

Результат — `` FString ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GameplayTag `` | `` FGameplayTag `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:GetDebugStringFromGameplayTag ``

## `` BlueprintGameplayTagLibrary:GetDebugStringFromGameplayTagContainer ``

Возвращает список всех тегов игрового процесса в контейнере тегов в виде FString для отладки.

@param TagContainer  Контейнер тегов, из которого нужно получить строку отладки.

Результат — `` FString ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagContainer `` | `` FGameplayTagContainer `` | out, reference, const | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:GetDebugStringFromGameplayTagContainer ``

## `` BlueprintGameplayTagLibrary:GetNumGameplayTagsInContainer ``

Получить количество тегов игрового процесса в указанном контейнере

@param TagContainer Контейнер тегов, из которого нужно получить количество тегов

@return Количество тегов в указанном контейнере

Результат — `` int32 ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagContainer `` | `` FGameplayTagContainer `` | out, reference, const | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:GetNumGameplayTagsInContainer ``

## `` BlueprintGameplayTagLibrary:GetOwnedGameplayTags ``

@return Теги, в данный момент принадлежащие объекту TagContainerInterface

Результат — `` FGameplayTagContainer ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagContainerInterface `` | `` TScriptInterface<IGameplayTagAssetInterface> `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:GetOwnedGameplayTags ``

## `` BlueprintGameplayTagLibrary:GetTagName ``

Возвращает FName этого тега

Результат — `` FName ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GameplayTag `` | `` FGameplayTag `` | out, reference, const | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:GetTagName ``

## `` BlueprintGameplayTagLibrary:HasAllMatchingGameplayTags ``

Проверить наличие в интерфейсе всех тегов игрового процесса, указанных в контейнере (расширяется до включения родительских тегов ресурса)

@param TagContainerInterface         Интерфейс контейнера тегов
@param OtherContainer                        Контейнер тегов

@return True, если в интерфейсе имеются все теги, находящиеся в контейнере

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagContainerInterface `` | `` TScriptInterface<IGameplayTagAssetInterface> `` | — | — |
| `` OtherContainer `` | `` FGameplayTagContainer `` | out, reference, const | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:HasAllMatchingGameplayTags ``

## `` BlueprintGameplayTagLibrary:HasAllTags ``

Проверить, содержит ли указанный контейнер тегов ВСЕ теги из другого контейнера

@param TagContainer                  Контейнер для проверки на соответствие всем тегам из другого контейнера
@param OtherContainer                Контейнер для сравнения. Если это значение не задано, проверка будет считаться выполненной
@param bExactMatch                   Если true, тег должен точно присутствовать, если false, то TagContainer будет учитывать родительские теги при сравнении

@return True, если контейнер содержит ВСЕ теги из другого контейнера

Результат — `` bool ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagContainer `` | `` FGameplayTagContainer `` | out, reference, const | — |
| `` OtherContainer `` | `` FGameplayTagContainer `` | out, reference, const | — |
| `` bExactMatch `` | `` bool `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:HasAllTags ``

## `` BlueprintGameplayTagLibrary:HasAnyMatchingGameplayTags ``

Проверить наличие в интерфейсе ЛЮБЫХ тегов игрового процесса, указанных в контейнере (расширяется до включения родительских тегов ресурса)

@param TagContainerInterface         Интерфейс контейнера тегов
@param OtherContainer                        Контейнер тегов

@return True, если в интерфейсе имеются ЛЮБЫЕ теги, находящиеся в контейнере

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagContainerInterface `` | `` TScriptInterface<IGameplayTagAssetInterface> `` | — | — |
| `` OtherContainer `` | `` FGameplayTagContainer `` | out, reference, const | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:HasAnyMatchingGameplayTags ``

## `` BlueprintGameplayTagLibrary:HasAnyTags ``

Проверить, содержит ли указанный контейнер тегов ЛЮБОЙ из тегов другого контейнера

@param TagContainer                  Контейнер для проверки на соответствие любому из тегов другого контейнера
@param OtherContainer                Контейнер для сравнения.
@param bExactMatch                   Если true, тег должен точно присутствовать, если false, то TagContainer будет учитывать родительские теги при сравнении

@return True, если контейнер содержит ЛЮБОЙ из тегов другого контейнера

Результат — `` bool ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagContainer `` | `` FGameplayTagContainer `` | out, reference, const | — |
| `` OtherContainer `` | `` FGameplayTagContainer `` | out, reference, const | — |
| `` bExactMatch `` | `` bool `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:HasAnyTags ``

## `` BlueprintGameplayTagLibrary:HasTag ``

Проверить, содержит ли контейнер тегов указанный тег

@param TagContainer                  Контейнер для проверки наличия тега
@param Tag                                   Тег, наличие которого нужно проверить в контейнере
@param bExactMatch                   Если true, тег должен точно присутствовать, если false, то TagContainer будет учитывать родительские теги при сравнении

@return True, если контейнер содержит указанный тег, в противном случае — false

Результат — `` bool ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagContainer `` | `` FGameplayTagContainer `` | out, reference, const | — |
| `` Tag `` | `` FGameplayTag `` | — | — |
| `` bExactMatch `` | `` bool `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:HasTag ``

## `` BlueprintGameplayTagLibrary:IsGameplayTagValid ``

Возвращает значение true, если в игровой процесс передан непустой тег

Результат — `` bool ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GameplayTag `` | `` FGameplayTag `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:IsGameplayTagValid ``

## `` BlueprintGameplayTagLibrary:IsTagQueryEmpty ``

Проверяет, пуст ли указанный запрос тега

@param TagQuery                              Запрос для проверки

@return True, если запрос пуст, в противном случае false.

Результат — `` bool ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagQuery `` | `` FGameplayTagQuery `` | out, reference, const | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:IsTagQueryEmpty ``

## `` BlueprintGameplayTagLibrary:MakeGameplayTagContainerFromArray ``

Создаёт FGameplayTagContainer из массива переданных тегов

Результат — `` FGameplayTagContainer ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GameplayTags `` | `` TArray<FGameplayTag> `` | out, reference, const | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:MakeGameplayTagContainerFromArray ``

## `` BlueprintGameplayTagLibrary:MakeGameplayTagContainerFromTag ``

Создаёт FGameplayTagContainer с одним тегом

Результат — `` FGameplayTagContainer ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SingleTag `` | `` FGameplayTag `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:MakeGameplayTagContainerFromTag ``

## `` BlueprintGameplayTagLibrary:MakeGameplayTagQuery ``

Создаёт литеральный FGameplayTagQuery

@param       TagQuery        значение для установки FGameplayTagQuery

@return      Возвращает литеральный FGameplayTagQuery

Результат — `` FGameplayTagQuery ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagQuery `` | `` FGameplayTagQuery `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:MakeGameplayTagQuery ``

## `` BlueprintGameplayTagLibrary:MakeGameplayTagQuery_MatchAllTags ``

Создаёт литеральный FGameplayTagQuery с предварительно заполненным выражением AllTagsMatch

@param        Значение InTags для выражения FGameplayTagQuery

@return      Литеральный FGameplayTagQuery

Результат — `` FGameplayTagQuery ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTags `` | `` FGameplayTagContainer `` | out, reference, const | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:MakeGameplayTagQuery_MatchAllTags ``

## `` BlueprintGameplayTagLibrary:MakeGameplayTagQuery_MatchAnyTags ``

Создаёт литеральный FGameplayTagQuery с предварительно заполненным выражением AnyTagsMatch

@param        Значение InTags для выражения FGameplayTagQuery

@return      Литеральный FGameplayTagQuery

Результат — `` FGameplayTagQuery ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTags `` | `` FGameplayTagContainer `` | out, reference, const | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:MakeGameplayTagQuery_MatchAnyTags ``

## `` BlueprintGameplayTagLibrary:MakeGameplayTagQuery_MatchNoTags ``

Создаёт литеральный FGameplayTagQuery с предварительно заполненным выражением NoTagsMatch

@param        Значение InTags для выражения FGameplayTagQuery

@return      Литеральный FGameplayTagQuery

Результат — `` FGameplayTagQuery ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTags `` | `` FGameplayTagContainer `` | out, reference, const | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:MakeGameplayTagQuery_MatchNoTags ``

## `` BlueprintGameplayTagLibrary:MakeLiteralGameplayTag ``

Создаёт литеральный FGameplayTag

Результат — `` FGameplayTag ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` FGameplayTag `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:MakeLiteralGameplayTag ``

## `` BlueprintGameplayTagLibrary:MakeLiteralGameplayTagContainer ``

Создаёт литеральный FGameplayTagContainer

Результат — `` FGameplayTagContainer ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` FGameplayTagContainer `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:MakeLiteralGameplayTagContainer ``

## `` BlueprintGameplayTagLibrary:MatchesAnyTags ``

Определить, совпадает ли TagOne с любым тегом в OtherContainer

@param TagOne                        Тег для сопоставления
@param OtherContainer        Контейнер для сравнения.
@param bExactMatch           Если true, тег должен точно присутствовать, если false, то TagOne будет учитывать родительские теги при сравнении

@return True, если TagOne совпадает с любыми тегами, явно присутствующими в OtherContainer

Результат — `` bool ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagOne `` | `` FGameplayTag `` | — | — |
| `` OtherContainer `` | `` FGameplayTagContainer `` | out, reference, const | — |
| `` bExactMatch `` | `` bool `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:MatchesAnyTags ``

## `` BlueprintGameplayTagLibrary:MatchesTag ``

Определить, совпадают ли TagOne и TagTwo

@param TagOne                        Тег для проверки совпадения
@param TagTwo                        Тег для проверки соответствия с ним
@param bExactMatch           Если true, тег должен точно присутствовать; если false, то TagOne будет включать свои родительские теги при совпадении

@return Значение True, если TagOne соответствует TagTwo

Результат — `` bool ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagOne `` | `` FGameplayTag `` | — | — |
| `` TagTwo `` | `` FGameplayTag `` | — | — |
| `` bExactMatch `` | `` bool `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:MatchesTag ``

## `` BlueprintGameplayTagLibrary:NotEqual_GameplayTag ``

Возвращает "true", если значения не равны (А != B)

Результат — `` bool ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` A `` | `` FGameplayTag `` | — | — |
| `` B `` | `` FGameplayTag `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:NotEqual_GameplayTag ``

## `` BlueprintGameplayTagLibrary:NotEqual_GameplayTagContainer ``

Возвращает "true", если значения не равны (А != B)

Результат — `` bool ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` A `` | `` FGameplayTagContainer `` | out, reference, const | — |
| `` B `` | `` FGameplayTagContainer `` | out, reference, const | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:NotEqual_GameplayTagContainer ``

## `` BlueprintGameplayTagLibrary:NotEqual_TagContainerTagContainer ``

Проверяет, не совпадает ли название контейнера тегов игрового процесса со строкой

Результат — `` bool ``.

Категория — PinOptions.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` A `` | `` FGameplayTagContainer `` | — | — |
| `` B `` | `` FString `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:NotEqual_TagContainerTagContainer ``

## `` BlueprintGameplayTagLibrary:NotEqual_TagTag ``

Проверяет, не совпадает ли название тега игрового процесса со строкой

Результат — `` bool ``.

Категория — PinOptions.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` A `` | `` FGameplayTag `` | — | — |
| `` B `` | `` FString `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:NotEqual_TagTag ``

## `` BlueprintGameplayTagLibrary:RemoveGameplayTag ``

Удаляет одиночный тег из пропущенного контейнера тегов. При обнаружении возвращает true.

@param InOutTagContainer             Дополнительно добавляемый контейнер.
@param Tag                                   Добавляемый в контейнер тег

Результат — `` bool ``.

Категория — GameplayTags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagContainer `` | `` FGameplayTagContainer `` | out, reference | — |
| `` Tag `` | `` FGameplayTag `` | — | — |

`` /Script/GameplayTags.BlueprintGameplayTagLibrary:RemoveGameplayTag ``

## `` GameplayTagAssetInterface:BP_GetOwnedGameplayTags ``

Получает находящиеся в собственности теги игрового процесса для ресурса.  Доступно для разрешения перенаправления существующих вызовов GetOwnedGameplayTags.  В схемах новые узлы будут использовать версию BlueprintGameplayTagLibrary.

Результат — `` FGameplayTagContainer ``.

Категория — GameplayTags.

Флаги — RequiredAPI, Native, Protected, BlueprintCallable, BlueprintPure, Const.

`` /Script/GameplayTags.GameplayTagAssetInterface:BP_GetOwnedGameplayTags ``

## `` GameplayTagAssetInterface:HasAllMatchingGameplayTags ``

Проверить, есть ли у ресурса теги игрового процесса, совпадающие со всеми указанными тегами (расширяется для включения родительских тегов ресурсов)

@param TagContainer                  Контейнер тега для проверки соответствия

@return True, если ресурс совпадает со всеми тегами игрового процесса; если контейнер пуст, будет установлено значение true

Результат — `` bool ``.

Категория — GameplayTags.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagContainer `` | `` FGameplayTagContainer `` | out, reference, const | — |

`` /Script/GameplayTags.GameplayTagAssetInterface:HasAllMatchingGameplayTags ``

## `` GameplayTagAssetInterface:HasAnyMatchingGameplayTags ``

Проверить, есть ли у ресурса теги игрового процесса, совпадающие с какими-либо указанными тегами (расширяется для включения родительских тегов ресурсов)

@param TagContainer                  Контейнер тега для проверки соответствия

@return True, если ресурс совпадает с какими-либо тегами игрового процесса; если контейнер пуст, будет установлено значение false

Результат — `` bool ``.

Категория — GameplayTags.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagContainer `` | `` FGameplayTagContainer `` | out, reference, const | — |

`` /Script/GameplayTags.GameplayTagAssetInterface:HasAnyMatchingGameplayTags ``

## `` GameplayTagAssetInterface:HasMatchingGameplayTag ``

Проверить, есть ли у ресурса тег игрового процесса, совпадающий с указанным тегом (расширяется для включения родительских тегов ресурсов)

@param TagToCheck    Тег для проверки соответствия

@return Возвращает true, если ресурс имеет совпадающий тег игрового процесса, в противном случае возвращает false

Результат — `` bool ``.

Категория — GameplayTags.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TagToCheck `` | `` FGameplayTag `` | — | — |

`` /Script/GameplayTags.GameplayTagAssetInterface:HasMatchingGameplayTag ``

