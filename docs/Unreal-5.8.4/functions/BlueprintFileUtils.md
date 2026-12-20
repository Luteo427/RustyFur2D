# BlueprintFileUtils

[Все модули](README.md)

## `` BlueprintFileUtilsBPLibrary:CopyFile ``

Копирует файл.

`` /Script/BlueprintFileUtils.BlueprintFileUtilsBPLibrary:CopyFile ``

## `` BlueprintFileUtilsBPLibrary:DeleteDirectory ``

Удаляет каталог и все файлы в нём, а также может удалять подкаталоги и файлы в них

@param Directory                             Удаляемый каталог
@param bMustExist                    Если true, то каталог должен существовать, в противном случае будет возвращать false
@param bDeleteRecursively    Если true, то все подкаталоги также удаляются.
                                                                       Если имеет значение false и каталоги не пусты, то удаление не происходит.
@return                                              True, если каталог успешно удалён; в противном случае — false

`` /Script/BlueprintFileUtils.BlueprintFileUtilsBPLibrary:DeleteDirectory ``

## `` BlueprintFileUtilsBPLibrary:DeleteFile ``

Удаляет файл.

`` /Script/BlueprintFileUtils.BlueprintFileUtilsBPLibrary:DeleteFile ``

## `` BlueprintFileUtilsBPLibrary:DirectoryExists ``

Проверяет существование каталога

@param Directory             Путь к каталогу для проверки
@return                              Возвращает значение true, если каталог существует, в противном случае — false

`` /Script/BlueprintFileUtils.BlueprintFileUtilsBPLibrary:DirectoryExists ``

## `` BlueprintFileUtilsBPLibrary:FileExists ``

Проверяет существование файла

@param Filename      Имя файла для проверки
@return                      Возвращает значение true, если имя файла существует, в противном случае — false

`` /Script/BlueprintFileUtils.BlueprintFileUtilsBPLibrary:FileExists ``

## `` BlueprintFileUtilsBPLibrary:FindFiles ``

Находит все файлы в заданном каталоге с дополнительным фильтром расширений файлов.

@param Directory             Абсолютный путь к каталогу для поиска. Например: "C:\UnrealEditor\Pictures"
@param FoundFiles    Все найденные файлы, соответствующие дополнительному фильтру FileExtension, или все файлы, если ни один из них не был указан.
@param FileExtension Если FileExtension представляет собой пустую строку "", то будут найдены все файлы.
                                             В противном случае FileExtension может иметь расширение .EXT или просто EXT, и будут найдены только файлы с этим расширением.
@return                              Принимает значение true, если найден какой-либо элемент, в противном случае — false

`` /Script/BlueprintFileUtils.BlueprintFileUtilsBPLibrary:FindFiles ``

## `` BlueprintFileUtilsBPLibrary:FindRecursive ``

Находит все файлы и (или) каталоги в пределах данного каталога и любых подкаталогов.  Файлы можно найти с помощью дополнительного фильтра расширений файлов.

@param StartDirectory        Абсолютный путь к каталогу для начала поиска. Пример: "C:\UnrealEditor\Pictures"
@param FoundPaths            Все пути (к каталогам и (или) файлам) найдены
@param Wildcard                      Подстановочный символ, который можно использовать для поиска файлов или каталогов с определённым текстом в имени.
                                                               Например, *.png, чтобы найти все файлы, заканчивающиеся расширением PNG; *images*, чтобы найти что-то со словом "images" (изображения)
                                                     В противном случае FileExtension может иметь расширение .EXT или просто EXT и тогда будут найдены только файлы с этим расширением.
                                                     Не применяется к каталогам
@param bFindFiles            Необходимость находить файлы
@param bFindDirectories      Необходимость находить каталоги
@return                                      Возвращает значение true, если что-то будет найдено. В противном случае — false

`` /Script/BlueprintFileUtils.BlueprintFileUtilsBPLibrary:FindRecursive ``

## `` BlueprintFileUtilsBPLibrary:GetUserDirectory ``

Получить каталог пользователей.  Зависит от платформы (обычно что-то вроде MyDocuments или домашнего каталога пользователя

`` /Script/BlueprintFileUtils.BlueprintFileUtilsBPLibrary:GetUserDirectory ``

## `` BlueprintFileUtilsBPLibrary:MakeDirectory ``

Создаёт новый каталог и, при необходимости, подкаталоги

@param Path                  Путь к создаваемому каталогу
@param bCreateTree   Если true, создаётся все дерево каталогов, если оно не существует.  В противном случае, если возможно, создаётся только конечный каталог
@return                              Возвращает true, если каталог был создан, иначе — false

`` /Script/BlueprintFileUtils.BlueprintFileUtilsBPLibrary:MakeDirectory ``

