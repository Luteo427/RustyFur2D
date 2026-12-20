# DMXRuntime

[Все модули](README.md)

## `` DMXComponent:GetFixturePatch ``

Получает коммутатор светильника, используемый в компоненте

`` /Script/DMXRuntime.DMXComponent:GetFixturePatch ``

## `` DMXComponent:OnFixturePatchReceivedDMX ``

Вызывается, когда коммутатор светильника получил DMX

`` /Script/DMXRuntime.DMXComponent:OnFixturePatchReceivedDMX ``

## `` DMXComponent:SetFixturePatch ``

Устанавливает коммутатор светильника, используемый в компоненте

`` /Script/DMXRuntime.DMXComponent:SetFixturePatch ``

## `` DMXComponent:SetReceiveDMXFromPatch ``

Устанавливает, должен ли компонент получать DMX из коммутатора. Учтите, что эта настройка сохраняется с компонентом при вызове в редакторе.

`` /Script/DMXRuntime.DMXComponent:SetReceiveDMXFromPatch ``

## `` DMXEntityFixturePatch:ContainsAttribute ``

Возвращает значение true, если коммутатор светильника содержит указанный атрибут и может его использовать для отправки и получения DMX.

`` /Script/DMXRuntime.DMXEntityFixturePatch:ContainsAttribute ``

## `` DMXEntityFixturePatch:ConvertAttributeMapToRawMap ``

Преобразует карту названий атрибутов с их значениями DMX в карту каналов DMX с их значениями DMX.

`` /Script/DMXRuntime.DMXEntityFixturePatch:ConvertAttributeMapToRawMap ``

## `` DMXEntityFixturePatch:ConvertToValidMap ``

Удаляет любое название атрибута, которое нельзя передать или получить коммутатором светильника, из названия атрибута в карту значений DMX

`` /Script/DMXRuntime.DMXEntityFixturePatch:ConvertToValidMap ``

## `` DMXEntityFixturePatch:CreateFixturePatchInLibrary ``

Создаёт новый коммутатор светильника в библиотеке DMX, используя указанный тип светильника

`` /Script/DMXRuntime.DMXEntityFixturePatch:CreateFixturePatchInLibrary ``

## `` DMXEntityFixturePatch:GetAllAttributesInActiveMode ``

Возвращает массив атрибутов для текущего активного режима.
Атрибуты за пределами диапазона каналов активного режима игнорируются.

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetAllAttributesInActiveMode ``

## `` DMXEntityFixturePatch:GetAllMatrixCells ``

Получает все ячейки матрицы

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetAllMatrixCells ``

## `` DMXEntityFixturePatch:GetAttributeChannelAssignments ``

Возвращает карту атрибутов и их присвоенные каналы

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetAttributeChannelAssignments ``

## `` DMXEntityFixturePatch:GetAttributeDefaultMap ``

Возвращает карту названий функций и значений по умолчанию.
Функции за пределами диапазона каналов активного режима игнорируются.

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetAttributeDefaultMap ``

## `` DMXEntityFixturePatch:GetAttributeFunctionsMap ``

Возвращает карту атрибутов и названий функций.
Атрибуты за пределами диапазона каналов активного режима игнорируются.

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetAttributeFunctionsMap ``

## `` DMXEntityFixturePatch:GetAttributeSignalFormats ``

Возвращает карту названий функций и их типов данных.

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetAttributeSignalFormats ``

## `` DMXEntityFixturePatch:GetAttributeValue ``

Извлекает значение атрибута. Завершится ошибкой и вернёт 0, если атрибут не существует.

@param Attribute     Атрибут, из которого нужно получить значение.
@param bSuccess      Был ли атрибут найден в этом коммутаторе светильника
@return                      Значение функции, связанное с выбранным атрибутом (если он был найден).

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetAttributeValue ``

## `` DMXEntityFixturePatch:GetAttributeValues ``

Возвращает значение каждого атрибута или ноль, если значение не было получено.

@param AttributesValues      Вывод: полученная карта атрибутов со своими значениями

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetAttributeValues ``

## `` DMXEntityFixturePatch:GetCellAttributes ``

Получает названия всех атрибутов ячейки

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetCellAttributes ``

## `` DMXEntityFixturePatch:GetChannelSpan ``

Возвращает количество каналов, которые этот коммутатор занимает с функциями светильника, из его активного режима, либо значение 0, если у коммутатора нет допустимого активного режима

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetChannelSpan ``

## `` DMXEntityFixturePatch:GetEndingChannel ``

Возвращает последний канал коммутатора

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetEndingChannel ``

## `` DMXEntityFixturePatch:GetMatrixCell ``

Координата ячейки X/Y

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetMatrixCell ``

## `` DMXEntityFixturePatch:GetMatrixCellChannelsAbsolute ``

Координата ячейки X/Y

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetMatrixCellChannelsAbsolute ``

## `` DMXEntityFixturePatch:GetMatrixCellChannelsAbsoluteWithValidation ``

Координата ячейки X/Y

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetMatrixCellChannelsAbsoluteWithValidation ``

## `` DMXEntityFixturePatch:GetMatrixCellChannelsRelative ``

Координата ячейки X/Y

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetMatrixCellChannelsRelative ``

## `` DMXEntityFixturePatch:GetMatrixCellValues ``

Координата ячейки X/Y

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetMatrixCellValues ``

## `` DMXEntityFixturePatch:GetMatrixProperties ``

Получает свойства светильника матрицы, возвращает false, если коммутатор не использует светильник матрицы

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetMatrixProperties ``

## `` DMXEntityFixturePatch:GetNormalizedAttributeValue ``

Извлекает нормализованное значение атрибута. Завершится ошибкой и вернёт 0, если атрибут не существует.

@param Attribute     Атрибут, из которого нужно получить значение.
@param bSuccess      Был ли атрибут найден в этом коммутаторе светильника
@return                      Значение функции, связанное с выбранным атрибутом (если он был найден).

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetNormalizedAttributeValue ``

## `` DMXEntityFixturePatch:GetNormalizedAttributeValues ``

Возвращает нормализованное значение каждого атрибута или ноль, если значение не было получено.

@param AttributesValues      Out: результирующая карта атрибутов со своими нормализованными значениями

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetNormalizedAttributeValues ``

## `` DMXEntityFixturePatch:GetNormalizedMatrixCellValues ``

Координата ячейки X/Y

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetNormalizedMatrixCellValues ``

## `` DMXEntityFixturePatch:GetStartingChannel ``

Получить начальный канал

`` /Script/DMXRuntime.DMXEntityFixturePatch:GetStartingChannel ``

## `` DMXEntityFixturePatch:IsMapValid ``

Возвращает true, если коммутатор светильника содержит все атрибуты в имени атрибута для карты значений DMX.

`` /Script/DMXRuntime.DMXEntityFixturePatch:IsMapValid ``

## `` DMXEntityFixturePatch:RemoveFixturePatchFromLibrary ``

Удаляет коммутатор светильника из библиотеки DMX

`` /Script/DMXRuntime.DMXEntityFixturePatch:RemoveFixturePatchFromLibrary ``

## `` DMXEntityFixturePatch:SendDMX ``

Отправлять DMX с использованием названий атрибутов и целочисленных значений.

`` /Script/DMXRuntime.DMXEntityFixturePatch:SendDMX ``

## `` DMXEntityFixturePatch:SendDefaultValues ``

Отправляет значение по умолчанию для всех атрибутов, включая атрибуты матрицы.
Обратите внимание: вызовы не будут отслеживаться в "Отслеживании конфликтов DMX".

`` /Script/DMXRuntime.DMXEntityFixturePatch:SendDefaultValues ``

## `` DMXEntityFixturePatch:SendMatrixCellValue ``

Координата ячейки X/Y

`` /Script/DMXRuntime.DMXEntityFixturePatch:SendMatrixCellValue ``

## `` DMXEntityFixturePatch:SendMatrixCellValueWithAttributeMap ``

Координата ячейки X/Y

`` /Script/DMXRuntime.DMXEntityFixturePatch:SendMatrixCellValueWithAttributeMap ``

## `` DMXEntityFixturePatch:SendNormalizedMatrixCellValue ``

Координата ячейки X/Y

`` /Script/DMXRuntime.DMXEntityFixturePatch:SendNormalizedMatrixCellValue ``

## `` DMXEntityFixturePatch:SendZeroValues ``

Отправляет нулевые значение для всех атрибутов, включая атрибуты матрицы.
Обратите внимание: вызовы не будут отслеживаться в "Отслеживании конфликтов DMX".

`` /Script/DMXRuntime.DMXEntityFixturePatch:SendZeroValues ``

## `` DMXEntityFixturePatch:SetFixtureType ``

Устанавливает тип используемого светильника

`` /Script/DMXRuntime.DMXEntityFixturePatch:SetFixtureType ``

## `` DMXEntityFixturePatch:SetStartingChannel ``

Устанавливает начальный канал коммутатора светильника.

`` /Script/DMXRuntime.DMXEntityFixturePatch:SetStartingChannel ``

## `` DMXEntityFixturePatch:SetUniverseID ``

Задаёт идентификатор Universe для коммутатора

`` /Script/DMXRuntime.DMXEntityFixturePatch:SetUniverseID ``

## `` DMXEntityFixtureType:CreateFixtureTypeInLibrary ``

Создаёт новый тип светильника в библиотеке DMX

`` /Script/DMXRuntime.DMXEntityFixtureType:CreateFixtureTypeInLibrary ``

## `` DMXEntityFixtureType:RemoveFixtureTypeFromLibrary ``

Удаляет тип светильника из библиотеки DMX

`` /Script/DMXRuntime.DMXEntityFixtureType:RemoveFixtureTypeFromLibrary ``

## `` DMXEntityReferenceConversions:Conv_ControllerObjToRef ``

Использование FDMXEntityControllerRef в качестве возвращаемого значения больше не поддерживается. Оставьте его там для выдачи устаревших предупреждений в C++.

`` /Script/DMXRuntime.DMXEntityReferenceConversions:Conv_ControllerObjToRef ``

## `` DMXEntityReferenceConversions:Conv_ControllerRefToObj ``

Использование FDMXEntityControllerRef в аргументах больше не поддерживается. Оставьте его там для выдачи устаревших предупреждений в C++.

`` /Script/DMXRuntime.DMXEntityReferenceConversions:Conv_ControllerRefToObj ``

## `` DMXImportGDTF:GetDMXModes ``

Подавлять предупреждения об устаревании для устаревшего типа возвращаемых данных UDMXImportGDTFDMXModes

`` /Script/DMXRuntime.DMXImportGDTF:GetDMXModes ``

## `` DMXSubsystem:BytesToInt ``

Преобразует последовательные значения канала DMX в 32-битное целочисленное значение.

@param Bytes                         Массив байтов, преобразованный в нормализованное значение. Поддерживается до 3-х байтов (24 бит).
@param bUseLSB                       Если true, массив байтов интерпретируется в формате с прямым порядком байтов (от наименее значимого), иначе — наоборот.

@return                                      Подписанное 32-битное целое значение.

`` /Script/DMXRuntime.DMXSubsystem:BytesToInt ``

## `` DMXSubsystem:BytesToNormalizedValue ``

Преобразует последовательные значения канала DMX в нормализованное значение.

@param Bytes                         Массив байтов, преобразованный в нормализованное значение. Поддерживается до 4-х байтов (32 бит).
@param bUseLSB                       Если true, байтовый массив возвращается в формате с прямым порядком байтов (от наименее значимого), иначе — наоборот.

@return                                      Нормализованное значение.

`` /Script/DMXRuntime.DMXSubsystem:BytesToNormalizedValue ``

## `` DMXSubsystem:ClearDMXBuffers ``

Удаляет все буферизованные данные DMX портов и коммутаторов светильников.
Эта функция удаляет содержимое буферов, но не обнуляет их.
Для сброса до значения по умолчанию или обнуления обратитесь к значениям составляющих коммутаторов светильников и передачи нулевого значения.

`` /Script/DMXRuntime.DMXSubsystem:ClearDMXBuffers ``

## `` DMXSubsystem:GetAllFixtureTypesInLibrary ``

Возвращает все типы светильников из библиотеки DMX.

`` /Script/DMXRuntime.DMXSubsystem:GetAllFixtureTypesInLibrary ``

## `` DMXSubsystem:GetAllFixturesInLibrary ``

Возвращает массив коммутаторов светильника в указанной библиотеке DMX.

`` /Script/DMXRuntime.DMXSubsystem:GetAllFixturesInLibrary ``

## `` DMXSubsystem:GetAllFixturesInUniverse ``

Возвращает массив коммутаторов светильника, расположенных в указанной вселенной.

`` /Script/DMXRuntime.DMXSubsystem:GetAllFixturesInUniverse ``

## `` DMXSubsystem:GetAllFixturesOfCategory ``

Возвращает массив коммутаторов светильника, расположенных в указанной категории.

`` /Script/DMXRuntime.DMXSubsystem:GetAllFixturesOfCategory ``

## `` DMXSubsystem:GetAllFixturesOfType ``

Возвращает массив коммутаторов светильника, использующих указанный тип.

`` /Script/DMXRuntime.DMXSubsystem:GetAllFixturesOfType ``

## `` DMXSubsystem:GetAllFixturesWithTag ``

Возвращает массив коммутаторов светильника, имеющих пользовательский набор тегов.

`` /Script/DMXRuntime.DMXSubsystem:GetAllFixturesWithTag ``

## `` DMXSubsystem:GetAttributeLabel ``

Получает FName имени атрибута.

@param AttributeName         Структура имени атрибута.
@return                                      Возвращает имя атрибута

`` /Script/DMXRuntime.DMXSubsystem:GetAttributeLabel ``

## `` DMXSubsystem:GetDMXDataFromInputPort ``

Получает последние значения DMX из DMX Universe порта ввода DMX. Полученный массив будет пустым, если данные не DMX не будут получены.

`` /Script/DMXRuntime.DMXSubsystem:GetDMXDataFromInputPort ``

## `` DMXSubsystem:GetDMXDataFromOutputPort ``

Получает последние значения DMX из DMX Universe порта вывода DMX. Полученный массив будет пустым, если данные не DMX не будут получены.

`` /Script/DMXRuntime.DMXSubsystem:GetDMXDataFromOutputPort ``

## `` DMXSubsystem:GetDMXLibraries ``

Получает все библиотеки DMX в этом проекте и возвращает массив программных ссылок на объекты библиотек DMX, не загружая их.

`` /Script/DMXRuntime.DMXSubsystem:GetDMXLibraries ``

## `` DMXSubsystem:GetDMXSubsystem_Callable ``

Получить вызываемую подсистему DMX.

`` /Script/DMXRuntime.DMXSubsystem:GetDMXSubsystem_Callable ``

## `` DMXSubsystem:GetDMXSubsystem_Pure ``

Получить чистую подсистему DMX.

`` /Script/DMXRuntime.DMXSubsystem:GetDMXSubsystem_Pure ``

## `` DMXSubsystem:GetFixtureByName ``

Вернуть коммутатор светильника с указанным названием или недопустимый объект, если этому названию не соответствует ни один коммутатор светильника.

`` /Script/DMXRuntime.DMXSubsystem:GetFixtureByName ``

## `` DMXSubsystem:GetFixturePatch ``

Получает коммутатор светильника из ссылки на коммутатор светильника.

@param       InFixturePatch          Может использоваться, чтобы задать коммутатор светильника для ссылки.
@return                                              Коммутатор светильника, на который дана ссылка, или nullptr, если нет корректных ссылок на коммутатор светильника.

`` /Script/DMXRuntime.DMXSubsystem:GetFixturePatch ``

## `` DMXSubsystem:GetFixtureType ``

Получает тип светильника из ссылки на тип светильника.

@param       InFixtureType           Может использоваться, чтобы задать тип светильника для ссылки.
@return                                              Возвращает тип светильника, на который дана ссылка, или nullptr, если нет корректных ссылок на тип светильника.

`` /Script/DMXRuntime.DMXSubsystem:GetFixtureType ``

## `` DMXSubsystem:GetFixtureTypeByName ``

Вернуть тип светильника с указанным именем или недопустимый объект, если этому имени не соответствует ни один тип светильника.

`` /Script/DMXRuntime.DMXSubsystem:GetFixtureTypeByName ``

## `` DMXSubsystem:GetFunctionsMap ``

Получает карту функций на основе вашего активного режима из FixturePatch
@param InFixturePatch Выбранный коммутатор
@param       OutAttributesMap Карта выходных значений канала и функции
@return       Принимает значение true, если выходные значения получены успешно

`` /Script/DMXRuntime.DMXSubsystem:GetFunctionsMap ``

## `` DMXSubsystem:GetFunctionsValue ``

Получает значение канала функции по названию входной функции
@param       InName Поиск названия функции светильника
@param      InAttributesMap Карта выходных значений канала и функции
@return      Значение канала функции

`` /Script/DMXRuntime.DMXSubsystem:GetFunctionsValue ``

## `` DMXSubsystem:GetMatrixCell ``

Координата ячейки X/Y

`` /Script/DMXRuntime.DMXSubsystem:GetMatrixCell ``

## `` DMXSubsystem:GetMatrixCellChannelsAbsolute ``

Координата ячейки X/Y

`` /Script/DMXRuntime.DMXSubsystem:GetMatrixCellChannelsAbsolute ``

## `` DMXSubsystem:GetMatrixCellChannelsRelative ``

Координата ячейки X/Y

`` /Script/DMXRuntime.DMXSubsystem:GetMatrixCellChannelsRelative ``

## `` DMXSubsystem:GetMatrixCellValue ``

Координата ячейки X/Y

`` /Script/DMXRuntime.DMXSubsystem:GetMatrixCellValue ``

## `` DMXSubsystem:IntToNormalizedValue ``

Преобразует подписанное 32-битное целочисленное значение в нормализованное значение.

@param InValue                       32-битное целочисленное значение со знаком. Диапазон значения зависит от формата сигнала (например, 0–65535 для 16 бит). Слишком большие значения обрезаются.
@param bUseLSB                       Если true, байтовый массив возвращается в формате с прямым порядком байтов (от наименее значимого), иначе — наоборот.

@return                                      Нормализованное значение.

`` /Script/DMXRuntime.DMXSubsystem:IntToNormalizedValue ``

## `` DMXSubsystem:IntValueToBytes ``

Преобразует 32-битное целочисленное значение со знаком в массив значений канала DMX.

@param InValue                       32-битное целочисленное значение со знаком. Диапазон значений зависит от формата сигнала. Слишком большие значения обрезаются.
@param InSignalFormat        Задаёт разрешение получаемого байтового массива, т. е. точность получаемых данных (например, 0–65535 для 16 бит).
@param Bytes                         Полученный байтовый массив.
@param bUseLSB                       Если true, байтовый массив возвращается в формате с прямым порядком байтов (от наименее значимого), иначе — наоборот.

`` /Script/DMXRuntime.DMXSubsystem:IntValueToBytes ``

## `` DMXSubsystem:LoadDMXLibrariesSynchronous ``

Синхронно загружает все библиотеки DMX в этом проекте, возвращает массив библиотек DMX

`` /Script/DMXRuntime.DMXSubsystem:LoadDMXLibrariesSynchronous ``

## `` DMXSubsystem:NormalizedValueToBytes ``

Преобразует нормализованное значение в массив значений канала DMX.

@param InValue                       Нормализованное значение с плавающей запятой в диапазоне 0,0–1,0. Другие значения фиксируются.
@param InSignalFormat        Задаёт разрешение получаемого байтового массива, т. е. точность получаемых данных (например, 0–65535 для 16 бит).
@param Bytes                         Полученный байтовый массив.
@param bUseLSB                       Если true, байтовый массив возвращается в формате с прямым порядком байтов (от наименее значимого), иначе — наоборот.

`` /Script/DMXRuntime.DMXSubsystem:NormalizedValueToBytes ``

## `` DMXSubsystem:PatchIsOfSelectedType ``

Возвращает true, если коммутатор светильника относится к определённому FixtureType

@param       InFixturePatch Проверяемый коммутатор светильника
@param       Значение RefTypeValue типа FixtureTypeRef, проверяемое для коммутатора светильника.
@return      Возвращает true, если коммутатор светильника соответствует типу светильника.

`` /Script/DMXRuntime.DMXSubsystem:PatchIsOfSelectedType ``

## `` DMXSubsystem:PixelMappingDistributionSort ``

Отсортировать массив в соответствии с выбранным шаблоном распределения.

`` /Script/DMXRuntime.DMXSubsystem:PixelMappingDistributionSort ``

## `` DMXSubsystem:SendDMXToOutputPort ``

Отправляет DMX через выходной порт.

`` /Script/DMXRuntime.DMXSubsystem:SendDMXToOutputPort ``

## `` DMXSubsystem:SetMatrixCellValue ``

Координата ячейки X/Y

`` /Script/DMXRuntime.DMXSubsystem:SetMatrixCellValue ``

## `` MovieSceneDMXLibrarySection:AddFixturePatch ``

Добавляет одиночный коммутатор в секцию

`` /Script/DMXRuntime.MovieSceneDMXLibrarySection:AddFixturePatch ``

## `` MovieSceneDMXLibrarySection:AddFixturePatches ``

Добавляет все коммутаторы в раздел

`` /Script/DMXRuntime.MovieSceneDMXLibrarySection:AddFixturePatches ``

## `` MovieSceneDMXLibrarySection:ContainsFixturePatch ``

Проверить, анимирует ли эта секция функции коммутатора светильника

`` /Script/DMXRuntime.MovieSceneDMXLibrarySection:ContainsFixturePatch ``

## `` MovieSceneDMXLibrarySection:GetFixturePatchChannelEnabled ``

Возвращает информацию о том, включён ли в данный момент канал кривой функции коммутатора светильника

`` /Script/DMXRuntime.MovieSceneDMXLibrarySection:GetFixturePatchChannelEnabled ``

## `` MovieSceneDMXLibrarySection:GetFixturePatches ``

Получить список коммутаторов светильника, анимируемых этой секцией

`` /Script/DMXRuntime.MovieSceneDMXLibrarySection:GetFixturePatches ``

## `` MovieSceneDMXLibrarySection:GetNumPatches ``

Получает список анимированных коммутаторов светильника и их каналов кривых

`` /Script/DMXRuntime.MovieSceneDMXLibrarySection:GetNumPatches ``

## `` MovieSceneDMXLibrarySection:RemoveFixturePatch ``

Удалить все функции коммутатора светильника

`` /Script/DMXRuntime.MovieSceneDMXLibrarySection:RemoveFixturePatch ``

## `` MovieSceneDMXLibrarySection:SetFixturePatchActiveMode ``

Устанавливает активный режим для коммутатора светильника

`` /Script/DMXRuntime.MovieSceneDMXLibrarySection:SetFixturePatchActiveMode ``

## `` MovieSceneDMXLibrarySection:ToggleFixturePatchChannel ``

Переключить видимость и расчёт функции коммутатора светильника.
В невидимом состоянии функция не будет отправлять свои данные в протокол DMX.

`` /Script/DMXRuntime.MovieSceneDMXLibrarySection:ToggleFixturePatchChannel ``

