# SourceControl

[Все модули](README.md)

## `` SourceControlHelpers:AsyncQueryFileState ``

Асинхронный запрос состояния контроля исходного кода для указанного файла.

@param        FileStateCallback Состояние контроля исходного кода — см. USourceControlState. Если не удалось установить значения, то bIsValid примет значение false.
@param        InFile                    Запрашиваемый файл — это может быть полный путь, относительный путь, длинное название пакета, путь к ресурсу или текстовый путь экспорта (часто хранится в буфере обмена)
@param        bSilent                   если false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого информацию об ошибках можно извлечь через LastErrorMsg().

Результат — `` void ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FileStateCallback `` | `` FQueryFileStateDelegate `` | — | — |
| `` InFile `` | `` FString `` | — | — |
| `` bSilent `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:AsyncQueryFileState ``

## `` SourceControlHelpers:AsyncQueryFileStates ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FileStateCallback `` | `` FQueryFileStateDelegate `` | — | — |
| `` InFiles `` | `` TArray<FString> `` | — | — |
| `` bSilent `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:AsyncQueryFileStates ``

## `` SourceControlHelpers:CheckInFile ``

Зафиксировать изменения в файл, используя текущую систему контроля исходного кода.
@note        Блокируется до завершения действия.

@param       InFile                  Для фиксируемого файла можно указать полный путь, относительный путь, длинное название пакета, путь к ресурсу или экспортированный текст пути (часто хранится в буфере обмена)
@param       InDescription   Описание фиксации
@param       bSilent                 если установлено false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого любое сообщение об ошибке можно извлечь с помощью LastErrorMsg().
@param       bKeepCheckedOut Сохранять файлы в извлечённом состоянии после фиксации. Это помогает поддерживать "права владения" файлами при необходимости дальнейших операций.
@return     Возвращает true при успешном выполнении, false в случае ошибки. Для получения дополнительной информации можно вызвать LastErrorMsg().

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFile `` | `` FString `` | — | — |
| `` InDescription `` | `` FString `` | — | — |
| `` bSilent `` | `` bool `` | — | `` false `` |
| `` bKeepCheckedOut `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:CheckInFile ``

## `` SourceControlHelpers:CheckInFiles ``

Зафиксировать изменения в файл, используя текущую систему контроля исходного кода.
@note        Блокируется до завершения действия.

@param       InFiles                 Для фиксируемых файлов можно указать полный путь, относительный путь, длинное название пакета, путь к ресурсу или экспортированный текст пути (часто хранится в буфере обмена)
@param       InDescription   Описание для регистрации
@param       bSilent                 если false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого юбое сообщение об ошибке можно извлечь с помощью LastErrorMsg().
@param       bKeepCheckedOut Сохранять файлы в извлечённом состоянии после фиксации. Это помогает поддерживать "права владения" файлами при необходимости дальнейших операций.
@return     Возвращает true при успешном выполнении, false в случае ошибки. Для получения дополнительной информации можно вызвать LastErrorMsg().

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFiles `` | `` TArray<FString> `` | out, reference, const | — |
| `` InDescription `` | `` FString `` | — | — |
| `` bSilent `` | `` bool `` | — | `` false `` |
| `` bKeepCheckedOut `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:CheckInFiles ``

## `` SourceControlHelpers:CheckOutFile ``

Использовать текущего установленного поставщика контроля исходного кода, чтобы извлечь файл.
@note        Блокируется до завершения действия.

@param       InFile          Извлекаемый файл — это может быть полный путь, относительный путь, длинное название пакета, путь к ресурсу или текстовый путь экспорта (часто хранится в буфере обмена)
@param       bSilent         если false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого информацию об ошибках можно извлечь через LastErrorMsg().
@return     Возвращает true при успешном выполнении, false в случае ошибки. Для получения дополнительной информации можно вызвать LastErrorMsg().

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFile `` | `` FString `` | — | — |
| `` bSilent `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:CheckOutFile ``

## `` SourceControlHelpers:CheckOutFiles ``

Использовать текущего установленного поставщика контроля исходного кода, чтобы извлечь указанные файлы.
@note        Блокируется до завершения действия.

@param       InFiles         Извлекаемые файлы — это может быть полный путь, относительный путь, длинное название пакета, путь к ресурсу или текстовый путь экспорта (часто хранится в буфере обмена)
@param       bSilent         если false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого информацию об ошибках можно извлечь через LastErrorMsg().
@return     Возвращает true при успешном выполнении, false в случае ошибки. Для получения дополнительной информации можно вызвать LastErrorMsg().

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFiles `` | `` TArray<FString> `` | out, reference, const | — |
| `` bSilent `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:CheckOutFiles ``

## `` SourceControlHelpers:CheckOutOrAddFile ``

Использовать текущего установленного поставщика контроля исходного кода, чтобы извлечь файл или отметить его для добавления.
@note        Блокируется до завершения действия.

@param       InFile          Извлекаемый/добавляемый файл — это может быть полный путь, относительный путь, длинное название пакета, путь к ресурсу или текстовый путь экспорта (часто хранится в буфере обмена)
@param       bSilent         если false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого информацию об ошибках можно извлечь через LastErrorMsg().
@return     Возвращает true при успешном выполнении, false в случае ошибки. Для получения дополнительной информации можно вызвать LastErrorMsg().

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFile `` | `` FString `` | — | — |
| `` bSilent `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:CheckOutOrAddFile ``

## `` SourceControlHelpers:CheckOutOrAddFiles ``

Использовать текущего установленного поставщика контроля исходного кода, чтобы извлечь файлы или отметить их для добавления.
@note        Блокируется до завершения действия.

@param       InFiles         Извлекаемые/добавляемые файлы — это может быть полный путь, относительный путь, длинное название пакета, путь к ресурсу или текстовый путь экспорта (часто хранится в буфере обмена)
@param       bSilent         если false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого информацию об ошибках можно извлечь через LastErrorMsg().
@return     Возвращает true при успешном выполнении, false в случае ошибки. Для получения дополнительной информации можно вызвать LastErrorMsg().

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFiles `` | `` TArray<FString> `` | out, reference, const | — |
| `` bSilent `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:CheckOutOrAddFiles ``

## `` SourceControlHelpers:CopyFile ``

Использовать текущего установленного поставщика контроля исходного кода, чтобы копировать файл.
@note        Блокируется до завершения действия.

@param       InSourceFile    Строка исходного файла, из которой будет осуществляться копирование — это может быть полный путь, относительный путь, длинное название пакета, путь к ресурсу или текстовый путь экспорта (часто хранится в буфере обмена)
@param       InDestFile              Строка исходного файла, из которой будет осуществляться копирование — это может быть полный путь, относительный путь, длинное название пакета, путь к ресурсу или текстовый путь экспорта (часто хранится в буфере обмена). Если речь идёт о пакете, используется то же расширение, что и для исходного файла.
@param       bSilent                 если false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого информацию об ошибках можно извлечь через LastErrorMsg().
@return     Возвращает true при успешном выполнении, false в случае ошибки. Для получения дополнительной информации можно вызвать LastErrorMsg().

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSourceFile `` | `` FString `` | — | — |
| `` InDestFile `` | `` FString `` | — | — |
| `` bSilent `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:CopyFile ``

## `` SourceControlHelpers:CurrentProvider ``

Определяет имя текущего поставщика инструмента контроля исходного кода.
@return      Возвращает имя текущего поставщика инструмента контроля исходного кода. Если поставщик не установлен, возвращается "Нет".

Результат — `` FString ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/SourceControl.SourceControlHelpers:CurrentProvider ``

## `` SourceControlHelpers:IsAvailable ``

Быстрая проверка активности и доступности текущего поставщика контроля исходного кода
(поставщики на базе сервера могут возвращать статус доступности сервера)

@return      Возвращает true, если контроль исходного кода доступен; в противном случае false

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/SourceControl.SourceControlHelpers:IsAvailable ``

## `` SourceControlHelpers:IsEnabled ``

Определить, включена ли система контроля исходного кода
@return      значение true, если включено, false — если нет

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/SourceControl.SourceControlHelpers:IsEnabled ``

## `` SourceControlHelpers:LastErrorMsg ``

Получить текст состояния, заданный системой SourceControl при возникновении ошибки независимо от того, установлен ли bSilent.
Устанавливать только при возникновении ошибки.

Результат — `` FText ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/SourceControl.SourceControlHelpers:LastErrorMsg ``

## `` SourceControlHelpers:MarkFileForAdd ``

Использовать текущего установленного поставщика контроля исходного кода, чтобы отметить файл для добавления. Ничего не делает (и возвращает значение true), если файл уже находится в SC
@note        Блокируется до завершения действия.

@param       InFile          Добавляемый файл — это может быть полный путь, относительный путь, длинное название пакета, путь к ресурсу или текстовый путь экспорта (часто хранится в буфере обмена)
@param       bSilent         если false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого информацию об ошибках можно извлечь через LastErrorMsg().
@return     Возвращает true при успешном выполнении, false в случае ошибки. Для получения дополнительной информации можно вызвать LastErrorMsg().

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFile `` | `` FString `` | — | — |
| `` bSilent `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:MarkFileForAdd ``

## `` SourceControlHelpers:MarkFileForDelete ``

Использовать текущего установленного поставщика контроля исходного кода, чтобы удалить файл из исходного кода и
удалить файл.
@note        Блокируется до завершения действия.

@param       InFile          Удаляемый файл — это может быть полный путь, относительный путь, длинное название пакета, путь к ресурсу или текстовый путь экспорта (часто хранится в буфере обмена)
@param       bSilent         если false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого информацию об ошибках можно извлечь через LastErrorMsg().
@return     Возвращает true при успешном выполнении, false в случае ошибки. Для получения дополнительной информации можно вызвать LastErrorMsg().

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFile `` | `` FString `` | — | — |
| `` bSilent `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:MarkFileForDelete ``

## `` SourceControlHelpers:MarkFilesForAdd ``

Использовать текущего установленного поставщика контроля исходного кода, чтобы отметить файлы для добавления. Ничего не делает (и возвращает значение true) для любого файла, который уже находится в SC
@note        Блокируется до завершения действия.

@param       InFiles         Извлекаемые файлы — это может быть полный путь, относительный путь, длинное название пакета, путь к ресурсу или текстовый путь экспорта (часто хранится в буфере обмена)
@param       bSilent         если false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого информацию об ошибках можно извлечь через LastErrorMsg().
@return     Возвращает true при успешном выполнении, false в случае ошибки. Для получения дополнительной информации можно вызвать LastErrorMsg().

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFiles `` | `` TArray<FString> `` | out, reference, const | — |
| `` bSilent `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:MarkFilesForAdd ``

## `` SourceControlHelpers:MarkFilesForDelete ``

Использовать текущего установленного поставщика контроля исходного кода, чтобы удалить файлы из исходного кода и удалить файлы.
@note        Блокируется до завершения действия.

@param       InFile          Удаляемый файл — это может быть полный путь, относительный путь, длинное название пакета, путь к ресурсу или текстовый путь экспорта (часто хранится в буфере обмена)
@param       bSilent         если false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого информацию об ошибках можно извлечь через LastErrorMsg().
@return     Возвращает true при успешном выполнении, false в случае ошибки. Для получения дополнительной информации можно вызвать LastErrorMsg().

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFiles `` | `` TArray<FString> `` | out, reference, const | — |
| `` bSilent `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:MarkFilesForDelete ``

## `` SourceControlHelpers:QueryFileState ``

Использовать текущего установленного поставщика контроля исходного кода, чтобы запросить состояние исходного кода файла.
@note        Блокируется до завершения действия.

@param        InFile                    Запрашиваемый файл — это может быть полный путь, относительный путь, длинное название пакета, путь к ресурсу или текстовый путь экспорта (часто хранится в буфере обмена)
@param        bSilent                   если false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого информацию об ошибках можно извлечь через LastErrorMsg().
@param      Состояние контроля исходного кода — см. USourceControlState. Если
                     не удалось установить значения, то bIsValid примет значение false.

Результат — `` FSourceControlState ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFile `` | `` FString `` | — | — |
| `` bSilent `` | `` bool `` | — | `` false `` |
| `` bUseSourceControlStateCache `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:QueryFileState ``

## `` SourceControlHelpers:QueryFileStateDelegate__DelegateSignature ``

Delegate to broadcast FileState upon AsyncQueryFileState completion

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FileStateOut `` | `` FSourceControlState `` | — | — |

`` /Script/SourceControl.SourceControlHelpers:QueryFileStateDelegate__DelegateSignature ``

## `` SourceControlHelpers:QueryFileStates ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FSourceControlState> ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFiles `` | `` TArray<FString> `` | — | — |
| `` bSilent `` | `` bool `` | — | `` false `` |
| `` bUseSourceControlStateCache `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:QueryFileStates ``

## `` SourceControlHelpers:RevertAndReloadPackages ``

Восстанавливает предоставленные файлы, затем перезагружает пакеты.
@param       InPackagesToRevert                                      Восстанавливаемые пакеты
@param       bRevertAll                                                      Восстановить все файлы
@param       bReloadWorld                                            Перезагрузить мир
@return Возвращает true в случае успеха.

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPackagesToRevert `` | `` TArray<FString> `` | out, reference, const | — |
| `` bRevertAll `` | `` bool `` | — | `` false `` |
| `` bReloadWorld `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:RevertAndReloadPackages ``

## `` SourceControlHelpers:RevertFile ``

Используйте текущий установленный поставщик контроля исходного кода, чтобы восстановить файл, даже если это приведёт к потере изменений.
@note        Блокируется до завершения действия.

@param       InFile  Восстанавливаемый файл — это может быть полный путь, относительный путь, длинное название пакета, путь к ресурсу или текстовый путь экспорта (часто хранится в буфере обмена)
@param       bSilent если false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого информацию об ошибках можно извлечь через LastErrorMsg().
@return     Возвращает true, если успех, false, если неудача. Для получения дополнительной информации можно вызвать LastErrorMsg().

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFile `` | `` FString `` | — | — |
| `` bSilent `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:RevertFile ``

## `` SourceControlHelpers:RevertFiles ``

С помощью установленного поставщика системы контроля версий восстановите файлы, даже если это может привести к потере изменений.
@note        Блокируется до завершения действия.

@param       InFiles Восстанавливаемые файлы — это может быть полный путь, относительный путь, длинное название пакета, путь к ресурсу или текстовый путь экспорта (часто хранится в буфере обмена)
@param       bSilent если false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого информацию об ошибках можно извлечь через LastErrorMsg().
@return     Возвращает true, если успех, false, если неудача. Для получения дополнительной информации можно вызвать LastErrorMsg().

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFiles `` | `` TArray<FString> `` | out, reference, const | — |
| `` bSilent `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:RevertFiles ``

## `` SourceControlHelpers:RevertUnchangedFile ``

Использовать текущего установленного поставщика контроля исходного кода, чтобы восстановить файл, при условии, что не вносились изменения.
@note        Блокируется до завершения действия.

@param       InFile  Извлекаемый файл — это может быть полный путь, относительный путь, длинное название пакета, путь к ресурсу или текстовый путь экспорта (часто хранится в буфере обмена)
@param       bSilent если false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого информацию об ошибках можно извлечь через LastErrorMsg().
@return     Возвращает true при успешном выполнении, false в случае ошибки. Для получения дополнительной информации можно вызвать LastErrorMsg().

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFile `` | `` FString `` | — | — |
| `` bSilent `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:RevertUnchangedFile ``

## `` SourceControlHelpers:RevertUnchangedFiles ``

Использовать текущего установленного поставщика контроля исходного кода, чтобы восстановить файлы, при условии, что не вносились изменения.
@note        Блокируется до завершения действия.

@param       InFiles         Извлекаемые файлы — это может быть полный путь, относительный путь, длинное название пакета, путь к ресурсу или текстовый путь экспорта (часто хранится в буфере обмена)
@param       bSilent если false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого информацию об ошибках можно извлечь через LastErrorMsg().
@return     Возвращает true при успешном выполнении, false в случае ошибки. Для получения дополнительной информации можно вызвать LastErrorMsg().

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFiles `` | `` TArray<FString> `` | out, reference, const | — |
| `` bSilent `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:RevertUnchangedFiles ``

## `` SourceControlHelpers:SyncFile ``

Использовать текущего установленного поставщика контроля исходного кода, чтобы синхронизировать файл или каталог с версией заголовка.
@note        Блокируется до завершения действия.

@param       InFile  Синхронизируемый файл или каталог — это может быть полный путь, относительный путь, длинное название пакета, путь к ресурсу или текстовый путь экспорта (часто хранится в буфере обмена)
@param        bSilent если false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого информацию об ошибках можно извлечь через LastErrorMsg().
@return     Возвращает true при успешном выполнении, false в случае ошибки. Для получения дополнительной информации можно вызвать LastErrorMsg().

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFile `` | `` FString `` | — | — |
| `` bSilent `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:SyncFile ``

## `` SourceControlHelpers:SyncFiles ``

Использовать текущего установленного поставщика контроля исходного кода, чтобы синхронизировать файлы или каталоги с версией заголовка.
@note        Блокируется до завершения действия.

@param       InFiles Синхронизируемые файлы или каталоги — это может быть полный путь, относительный путь, длинное название пакета, путь к ресурсу или текстовый путь экспорта (часто хранится в буфере обмена)
@param        bSilent если false (по умолчанию), информация обо всех ошибках записывается в журнал. Независимо от этого информацию об ошибках можно извлечь через LastErrorMsg().
@return     Возвращает true при успешном выполнении, false в случае ошибки. Для получения дополнительной информации можно вызвать LastErrorMsg().

Результат — `` bool ``.

Категория — Editor Scripting | Editor Revision Control Helpers.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFiles `` | `` TArray<FString> `` | out, reference, const | — |
| `` bSilent `` | `` bool `` | — | `` false `` |

`` /Script/SourceControl.SourceControlHelpers:SyncFiles ``

