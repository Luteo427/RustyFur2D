# DatasmithContent

[Все модули](README.md)

## `` DatasmithContentBlueprintLibrary:GetAllDatasmithUserData ``

Найти все пользовательские данные Datasmith для загруженных объектов определённого типа.
Это длительная операция, и поэтому она выполняется только в редакторе.
@param  ObjectClass             Класс объекта, по которому будет проводиться фильтрация (если указан). Если не указан, фильтрация не проводится
@param  OutUserData             Массив вывода данных пользователя Datasmith.

Результат — `` void ``.

Категория — Editor Scripting | Datasmith User Data.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectClass `` | `` TSubclassOf<UObject> `` | — | — |
| `` OutUserData `` | `` TArray<UDatasmithAssetUserData*> `` | out | — |

`` /Script/DatasmithContent.DatasmithContentBlueprintLibrary:GetAllDatasmithUserData ``

## `` DatasmithContentBlueprintLibrary:GetAllObjectsAndValuesForKey ``

Поиск всех загруженных объектов заданного типа, имеющих данные пользователя Datasmith, содержащие заданный опорный кадр и со связанными значениями.
Это длительная операция, поэтому она выполняется только в редакторе.
@param  Key                     Ключ для поиска данных пользователя Datasmith.
@param  ObjectClass             Класс объекта, по которому будет проводиться фильтрация (если указан); если не указан, фильтрация не выполняется
@param  OutObjects      Выходной массив объектов, для которых данные пользователя Datasmith совпадают с указанным ключом.
@param  OutValues       Выходной массив значений, связанных с каждым объектом в OutObjects.

Результат — `` void ``.

Категория — Editor Scripting | Datasmith User Data.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` FName `` | — | — |
| `` ObjectClass `` | `` TSubclassOf<UObject> `` | — | — |
| `` OutObjects `` | `` TArray<UObject*> `` | out | — |
| `` OutValues `` | `` TArray<FString> `` | out | — |

`` /Script/DatasmithContent.DatasmithContentBlueprintLibrary:GetAllObjectsAndValuesForKey ``

## `` DatasmithContentBlueprintLibrary:GetDatasmithUserData ``

Получить пользовательские данные Datasmith для указанного объекта.
@param       Object  Объект, от которого получаются пользовательские данные Datasmith.
@return                      Возвращает пользовательские данные Datasmith (если существуют, в противном случае nullptr)

Результат — `` UDatasmithAssetUserData* ``.

Категория — Datasmith User Data.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |

`` /Script/DatasmithContent.DatasmithContentBlueprintLibrary:GetDatasmithUserData ``

## `` DatasmithContentBlueprintLibrary:GetDatasmithUserDataKeysAndValuesForValue ``

Получить ключи и значения, для которых связанное значение содержит строку для сопоставления данных пользователя Datasmith для заданного объекта.
@param       Object                  Объект-источник данных пользователя Datasmith.
@param       StringToMatch   Строка для сопоставления значений.
@param       OutKeys                 Выходной массив ключей, для которых связанные значения содержат строку для сопоставления.
@param       OutValues               Выходной массив значений, связанных с ключами.

Результат — `` void ``.

Категория — Datasmith User Data.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |
| `` StringToMatch `` | `` FString `` | — | — |
| `` OutKeys `` | `` TArray<FName> `` | out | — |
| `` OutValues `` | `` TArray<FString> `` | out | — |

`` /Script/DatasmithContent.DatasmithContentBlueprintLibrary:GetDatasmithUserDataKeysAndValuesForValue ``

## `` DatasmithContentBlueprintLibrary:GetDatasmithUserDataValueForKey ``

Получить значение указанного ключа для данных пользователя Datasmith для заданного объекта.
@param       Object                  Объект-источник данных пользователя Datasmith.
@param       Key                                     Ключ для поиска в данных пользователя Datasmith.
@return                                              Значение строки, связанное с заданным ключом

Результат — `` FString ``.

Категория — Datasmith User Data.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |
| `` Key `` | `` FName `` | — | — |
| `` bPartialMatchKey `` | `` bool `` | — | `` false `` |

`` /Script/DatasmithContent.DatasmithContentBlueprintLibrary:GetDatasmithUserDataValueForKey ``

## `` DatasmithContentBlueprintLibrary:GetDatasmithUserDataValuesForKey ``

Получить значения заданного ключа для данных пользователя Datasmith для заданного объекта.
@param       Object                  Объект-источник данных пользователя Datasmith.
@param       Key                                     Ключ для поиска в данных пользователя Datasmith.
@param       bPartialMatchKey        Если true, проверить на содержание вместо точности совпадения.
@return                                              Значение строки, связанное с заданным ключом

Результат — `` TArray<FString> ``.

Категория — Datasmith User Data.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |
| `` Key `` | `` FName `` | — | — |
| `` bPartialMatchKey `` | `` bool `` | — | `` false `` |

`` /Script/DatasmithContent.DatasmithContentBlueprintLibrary:GetDatasmithUserDataValuesForKey ``

## `` DatasmithImportedSequencesActor:PlayLevelSequence ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — ImportedSequences.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequenceToPlay `` | `` ULevelSequence* `` | — | — |

`` /Script/DatasmithContent.DatasmithImportedSequencesActor:PlayLevelSequence ``

