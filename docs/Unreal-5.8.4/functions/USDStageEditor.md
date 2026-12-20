# USDStageEditor

[Все модули](README.md)

## `` UsdStageEditorBlueprintLibrary:ActionsImport ``

Импортирует открытую в данный момент сцену USD в постоянные ресурсы, акторы и компоненты UE на уровне.
Соответствует действию "Действия" –> "Импорт" в строке меню редактора сцены USD.
@param OutputContentFolder — Путь к контенту (например, "/Game/Imports") для получения импортированных ресурсов.
                                                             Если этот путь представляет собой пустую строку, будет показано диалоговое окно, которое позволит выбрать
                                                             папку.
@papam Options — Объект с параметрами, используемый для импорта.

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:ActionsImport ``

## `` UsdStageEditorBlueprintLibrary:CloseStageEditor ``

Закрывает окно редактора сцены USD, если оно открыто. Ничего не делает, если оно уже закрыто.
@return Возвращает значение true, если окно редактора сцен было закрыто этим действием.

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:CloseStageEditor ``

## `` UsdStageEditorBlueprintLibrary:ExportSelectedLayers ``

Экспортирует выбранные в настоящий момент слои в редакторе сцен USD в новые файлы по новому пути.
Соответствует нажатию на выбранные слои правой клавишей мыши в редакторе сцен USD и выбору пункта "Экспорт".
@param OutputDirectory Путь к каталогу (например, "C:/ExportFolder/") для экспортируемых файлов.
                         Если этот путь представляет собой пустую строку, будет показано диалоговое окно с возможностью выбрать
                         каталог.

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:ExportSelectedLayers ``

## `` UsdStageEditorBlueprintLibrary:FileClose ``

Закрывает открытую в настоящее время сцену USD (посредством удаления прикреплённого свойства RootLayer актора сцены).
Соответствует действию "Файл -> Закрыть" в строке меню редактора сцены USD.

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:FileClose ``

## `` UsdStageEditorBlueprintLibrary:FileExportAllLayers ``

Экспортирует все открытые слои в сцене USD в новые создаваемые файлы по новому пути.
Соответствует действию "Файл -> Экспортировать -> Все слои" в строке меню редактора сцены USD.
@param OutputDirectory Путь к каталогу (например, "C:/ExportFolder/") для экспортируемых файлов.
                         Если этот путь представляет собой пустую строку, будет показано диалоговое окно с возможностью выбрать
                         каталог.

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:FileExportAllLayers ``

## `` UsdStageEditorBlueprintLibrary:FileExportFlattenedLayerStack ``

Экспортирует открытый в данный момент этап USD в одиночный выровненный слой USD.
Соответствует действию "Файл -> Экспортировать -> Стек выровненного слоя" в строке меню редактора сцены USD.
@param OutputLayer - путь к файлу (например, "C:/ExportFolder/out.usda") для экспорта выровненного слоя.
                     Если этот путь представляет собой пустую строку, будет показано диалоговое окно с возможностью выбрать файл.

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:FileExportFlattenedLayerStack ``

## `` UsdStageEditorBlueprintLibrary:FileExportFlattenedStage ``

Экспортирует открытый в данный момент этап USD в одиночный выровненный слой USD.
Соответствует действию "Файл -> Экспортировать -> Выровненная сцена" в строке меню редактора сцены USD.
@param OutputLayer - путь к файлу (например, "C:/ExportFolder/out.usda") для экспорта выровненного слоя.
                     Если этот путь представляет собой пустую строку, будет показано диалоговое окно с возможностью выбрать файл.

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:FileExportFlattenedStage ``

## `` UsdStageEditorBlueprintLibrary:FileNew ``

Создаёт новый слой, хранящийся только в памяти, и открывает сцену USD с этим слоем в качестве корневого.
Соответствует действию "Файл" -> "Создать" в строке меню редактора сцены USD.

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:FileNew ``

## `` UsdStageEditorBlueprintLibrary:FileOpen ``

Открывает сцену USD из файла на диске.
Соответствует действию "Файл -> Открыть" в строке меню редактора сцены USD.
@param FilePath Путь к открываемому файлу слоя USD (например, "C:/Folder/MyFile.usda").
                  Если этот путь представляет собой пустую строку, будет показано диалоговое окно с возможностью выбрать файл.

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:FileOpen ``

## `` UsdStageEditorBlueprintLibrary:FileReload ``

Перезагружает все слои текущей сцены USD.
Соответствует действию "Файл" -> "Загрузить" в строке меню редактора сцены USD.

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:FileReload ``

## `` UsdStageEditorBlueprintLibrary:FileReset ``

Сбрасывает состояние текущей сцены USD (какие слои заглушены, текущая цель редактирования и т. д.).
Соответствует действию "Файл -> Сбросить состояние" в строке меню редактора сцены USD.

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:FileReset ``

## `` UsdStageEditorBlueprintLibrary:FileSave ``

Сохраняет открытую на данный момент сцену USD обратно на диск или в новый файл, если она ещё не сохранена.
Соответствует действию "Файл -> Сохранить" в строке меню редактора сцены USD.
@param OutputFilePathIfUnsaved — Путь к файлу (например: "C:/Folder/MyFile.usda"), который нужно использовать, если открытая
                                                                     на данный момент сцена ещё не сохранена.
                                 Если этот путь представляет собой пустую строку, будет показано диалоговое окно, позволяющее пользователю выбрать
                                 файл.

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:FileSave ``

## `` UsdStageEditorBlueprintLibrary:GetAttachedStageActor ``

Получает сведения об акторе, прикреплённом к редактору сцены USD, если таковой имеется.
Может вернуть значение nullptr при отсутствии прикреплённого актора.
@return Возвращает прикреплённый актор сцены.

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:GetAttachedStageActor ``

## `` UsdStageEditorBlueprintLibrary:GetSelectedLayerIdentifiers ``

Возвращает полные идентификаторы всех слоёв, которые в данный момент выбраны в редакторе сцены USD.
@return Возвращает список идентификаторов (например, ["c:/MyFolder/root.usda", "c:/MyFolder/sublayer.usda"])

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:GetSelectedLayerIdentifiers ``

## `` UsdStageEditorBlueprintLibrary:GetSelectedPrimPaths ``

Возвращает полные пути ко всем примитивам, выбранным в данный момент в редакторе сцены USD.
@return Возвращает пути к выбранным примитивам (например, ["/ParentPrim/Mesh", "/Root"])

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:GetSelectedPrimPaths ``

## `` UsdStageEditorBlueprintLibrary:GetSelectedPropertyMetadataNames ``

Возвращает имена выбранных в данный момент сущностей метаданных свойств на правой панели
редактора сцены USD.
@return Возвращает имена выбранных метаданных (например, ["documentation", "typeName"])

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:GetSelectedPropertyMetadataNames ``

## `` UsdStageEditorBlueprintLibrary:GetSelectedPropertyNames ``

Возвращает имена выбранных в данный момент свойств на правой панели редактора сцены USD.
@return Возвращает имена выбранных свойств (например, ["points", "displayColor"])

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:GetSelectedPropertyNames ``

## `` UsdStageEditorBlueprintLibrary:IsStageEditorOpened ``

Проверяет, открыто ли в данный момент окно редактора сцены USD.
@return Возвращает true, если окно редактора сцены открыто и доступно.

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:IsStageEditorOpened ``

## `` UsdStageEditorBlueprintLibrary:OpenStageEditor ``

Открывает окно редактора сцены USD или фокусирует его, если оно уже открыто.
@return Возвращает true, если окно редактора сцены открыто и доступно.

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:OpenStageEditor ``

## `` UsdStageEditorBlueprintLibrary:SetAttachedStageActor ``

Устанавливает, какой актор в данный момент прикреплён к редактору сцены USD.
Чтобы удалить прикреплённый актор сцены, задайте "Нет"/nullptr.
@param NewActor — выбираемый актор
@return Возвращает значение true, если к редактору сцены USD был прикреплён новый актор.

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:SetAttachedStageActor ``

## `` UsdStageEditorBlueprintLibrary:SetSelectedLayerIdentifiers ``

Устанавливает выбор слоя редактора сцены USD для всех слоёв с идентификаторами
в NewSelection. Предоставить пустой массив для очистки выбора.
@param NewSelection — Список выбираемых идентификаторов
                      (например: ["c:/MyFolder/root.usda", "c:/MyFolder/sublayer.usda"])

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:SetSelectedLayerIdentifiers ``

## `` UsdStageEditorBlueprintLibrary:SetSelectedPrimPaths ``

Устанавливает выбор примитивов редактора сцены USD на примитивы с путями, содержащимся в NewSelection.
Предоставить пустой массив для очистки выбора.
@param NewSelection — Список выбираемых путей примитивов (например: ["/ParentPrim/Mesh", "/Root"])

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:SetSelectedPrimPaths ``

## `` UsdStageEditorBlueprintLibrary:SetSelectedPropertyMetadataNames ``

Устанавливает выбор метаданных свойства редактора сцены USD для записей с названиями, содержащимися в NewSelection.
Предоставить пустой массив для очистки выбора.
@param NewSelection — Список выбираемых названий свойств (например: ["documentation", "typeName"])

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:SetSelectedPropertyMetadataNames ``

## `` UsdStageEditorBlueprintLibrary:SetSelectedPropertyNames ``

Устанавливает выбор свойства редактора сцены USD для свойств с названиями, содержащимися в NewSelection.
Предоставить пустой массив для очистки выбора.
@param NewSelection — Список выбираемых названий свойств (например: ["points", "displayColor"])

`` /Script/USDStageEditor.UsdStageEditorBlueprintLibrary:SetSelectedPropertyNames ``

