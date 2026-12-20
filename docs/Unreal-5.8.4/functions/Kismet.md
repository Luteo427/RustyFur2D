# Kismet

[Все модули](README.md)

## `` BatchProcessLibrary:RunBatch ``

Запустить пакет заданий в нескольких рабочих процессах и вернуть упорядоченные результаты.

@param JobJson    Полное описание задания в виде строки JSON:
                  {"Function": "<UFunction path>", "Arguments": [{...}, ...]}
@param NumWorkers Количество создаваемых рабочих процессов.
                  Передать 0 (по умолчанию) для автоматического выбора с учётом количества ядер.
@return           Строка массива JSON — по одному объекту на задание, в порядке отправки:
 [{"Passed": bool, "Output": "...", "ArgumentSummary": "..."}, ...]

Результат — `` FString ``.

Категория — BatchProcess.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` JobJson `` | `` FString `` | — | — |
| `` NumWorkers `` | `` int32 `` | — | `` 0 `` |

`` /Script/Kismet.BatchProcessLibrary:RunBatch ``

## `` BlueprintEditorToolMenuContext:GetBlueprintObj ``

В метаданных движка назначение этой функции не описано.

Результат — `` UBlueprint* ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Kismet.BlueprintEditorToolMenuContext:GetBlueprintObj ``

## `` JsonObjectGraphFunctionLibrary:Stringify ``

! ЭКСПЕРИМЕНТАЛЬНАЯ ФУНКЦИЯ !

Записывает предоставленные объекты в строковый вывод, используя формат JsonObjectGraph. Доступные
вложенные объекты будут включены автоматически. Если нужно, чтобы объекты, не входящие в корень, были представлены в
результатах строковой переменной, они должны быть включены в RootObjects

Примеры извлечения из Python:
 Вывод объекта:
     print( unreal.JsonObjectGraphFunctionLibrary.stringify([object], tuple()) )
 Print a list objects:
     print( unreal.JsonObjectGraphFunctionLibrary.stringify(objects, tuple()) )
 Вывод всего пакета с объектом:
     print( unreal.JsonObjectGraphFunctionLibrary.stringify([unreal.EditorAssetLibrary.get_package_for_object(object)], tuple()) )

@param       RootObjects             Объекты, записываемые на уровне корня
@param       Options                 Настройки формата записи
@param       ResultString    Объекты, выводимые строковой переменной

Результат — `` void ``.

Категория — Experimental|Json.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RootObjects `` | `` TArray<UObject*> `` | out, reference, const | — |
| `` Options `` | `` FJsonStringifyOptions `` | — | — |
| `` ResultString `` | `` FString `` | out | — |

`` /Script/Kismet.JsonObjectGraphFunctionLibrary:Stringify ``

## `` JsonObjectGraphFunctionLibrary:WriteBlueprintClassToTempFile ``

! ЭКСПЕРИМЕНТАЛЬНАЯ ФУНКЦИЯ !

Записывает во временный файл только класс и CDO предоставленной схемы,
используя формат JsonObjectGraph. Исключает данные "только для ".

@param       BP                              Схема, записываемая в файл
@param       Label                   Метка для идентификации временного файла
@param       OutFilename             Название записанного файла. Если файл не записан — отсутствует

Результат — `` void ``.

Категория — Experimental|Json.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BP `` | `` UBlueprint* `` | const | — |
| `` Label `` | `` FString `` | — | — |
| `` Options `` | `` FJsonStringifyOptions `` | — | — |
| `` OutFilename `` | `` FString `` | out | — |

`` /Script/Kismet.JsonObjectGraphFunctionLibrary:WriteBlueprintClassToTempFile ``

## `` JsonObjectGraphFunctionLibrary:WritePackageToTempFile ``

! ЭКСПЕРИМЕНТАЛЬНАЯ ФУНКЦИЯ !

Записывает все объекты в пакете предоставленного объекта во временный файл,
используя формат JsonObjectGraph.

@param       BP                              Объект, содержимое пакета с которым записывается в файл
@param       Label                   Метка для идентификации временного файла
@param       Options                 Настройки формата записи

@param       OutFilename             Название записанного файла. Если файл не записан — отсутствует

Результат — `` void ``.

Категория — Experimental|Json.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | const | — |
| `` Label `` | `` FString `` | — | — |
| `` Options `` | `` FJsonStringifyOptions `` | — | — |
| `` OutFilename `` | `` FString `` | out | — |

`` /Script/Kismet.JsonObjectGraphFunctionLibrary:WritePackageToTempFile ``

