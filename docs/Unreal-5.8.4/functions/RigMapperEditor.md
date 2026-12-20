# RigMapperEditor

[Все модули](README.md)

## `` RigMapperEditorSubsystem:ConvertAnimSequence ``

Переназначить последовательность анимации другой существующей последовательности анимации, используя заданные определения
Целевая скорость последовательности останется неизменной (при необходимости обратитесь к SetAnimSequenceRate)

`` /Script/RigMapperEditor.RigMapperEditorSubsystem:ConvertAnimSequence ``

## `` RigMapperEditorSubsystem:ConvertAnimSequenceNew ``

Переназначить последовательность анимации новой последовательности анимации, используя заданные определения

`` /Script/RigMapperEditor.RigMapperEditorSubsystem:ConvertAnimSequenceNew ``

## `` RigMapperEditorSubsystem:ConvertAnimSequenceToControlRigSection ``

Преобразовать AnimSequence в существующую секцию регулятора каркаса, переназначив её с помощью заданных определений
В настоящее время поддерживаются каналы преобразования, Vector2D и значения с плавающей запятой регулятора каркаса
Целевая скорость последовательности останется без изменений

`` /Script/RigMapperEditor.RigMapperEditorSubsystem:ConvertAnimSequenceToControlRigSection ``

## `` RigMapperEditorSubsystem:ConvertAnimSequenceToControlRigSectionNew ``

Преобразовать AnimSequence в секцию регулятора каркаса в новом видеоряде, переназначив её с помощью заданных определений
В настоящее время поддерживаются каналы преобразования, Vector2D и значения с плавающей запятой регулятора каркаса

`` /Script/RigMapperEditor.RigMapperEditorSubsystem:ConvertAnimSequenceToControlRigSectionNew ``

## `` RigMapperEditorSubsystem:ConvertAnimSequenceToCsv ``

Экспортировать CSV-файл из последовательности анимации, переназначая его с помощью заданных определений

`` /Script/RigMapperEditor.RigMapperEditorSubsystem:ConvertAnimSequenceToCsv ``

## `` RigMapperEditorSubsystem:ConvertControlRigSection ``

Преобразовать секцию регулятора каркаса в другую существующую секцию регулятора каркаса, переназначив её с помощью заданных определений
В настоящее время поддерживаются каналы преобразования, Vector2D и значения с плавающей запятой регулятора каркаса
Целевая скорость последовательности останется без изменений

`` /Script/RigMapperEditor.RigMapperEditorSubsystem:ConvertControlRigSection ``

## `` RigMapperEditorSubsystem:ConvertControlRigSectionNew ``

Преобразовать секцию регулятора каркаса в секцию в новом видеоряду, переназначив её с помощью заданных определений
Каналы преобразования, Vector2D и значения с плавающей запятой регулятора каркаса в настоящее время поддерживаются

`` /Script/RigMapperEditor.RigMapperEditorSubsystem:ConvertControlRigSectionNew ``

## `` RigMapperEditorSubsystem:ConvertControlRigSectionToAnimSequence ``

Преобразовать секцию регулятора каркаса в существующую AnimSequence, переназначив её с помощью заданных определений
Целевая скорость последовательности останется неизменной

`` /Script/RigMapperEditor.RigMapperEditorSubsystem:ConvertControlRigSectionToAnimSequence ``

## `` RigMapperEditorSubsystem:ConvertControlRigSectionToAnimSequenceNew ``

Преобразовать секцию регулятора каркаса в новый ресурс AnimSequence, переназначив её с помощью заданных определений

`` /Script/RigMapperEditor.RigMapperEditorSubsystem:ConvertControlRigSectionToAnimSequenceNew ``

## `` RigMapperEditorSubsystem:ConvertControlRigSectionToCsv ``

Экспортировать CSV-файл из секции регулятора каркаса, переназначая его с помощью заданных определений

`` /Script/RigMapperEditor.RigMapperEditorSubsystem:ConvertControlRigSectionToCsv ``

## `` RigMapperEditorSubsystem:ConvertCsv ``

Переназначить CSV-файл, используя заданные определения и, при необходимости, выдавая отдельные файлы для вывода каждого определения
Следующий заголовок должен появиться в первой строке CSV-файла: curve_name, frame_number, value

`` /Script/RigMapperEditor.RigMapperEditorSubsystem:ConvertCsv ``

## `` RigMapperEditorSubsystem:ConvertCsvToAnimSequence ``

Импортировать CSV-файл в существующую последовательность анимации, переназначая его с помощью заданных определений
Следующий заголовок должен появиться в первой строке CSV-файла: curve_name, frame_number, value
Целевая скорость последовательности останется неизменной (при необходимости обратитесь к SetAnimSequenceRate)

`` /Script/RigMapperEditor.RigMapperEditorSubsystem:ConvertCsvToAnimSequence ``

## `` RigMapperEditorSubsystem:ConvertCsvToAnimSequenceNew ``

Импортировать CSV-файл в новый ресурс последовательности анимации, переназначая его с помощью заданных определений
Следующий заголовок должен появиться в первой строке CSV-файла: curve_name, frame_number, value

`` /Script/RigMapperEditor.RigMapperEditorSubsystem:ConvertCsvToAnimSequenceNew ``

## `` RigMapperEditorSubsystem:ConvertCsvToControlRigSection ``

Импортировать CSV-файл в заданную секцию регулятора каркаса, переназначая его с помощью заданных определений
В первой строке CSV-файла должен появиться следующий заголовок: curve_name, frame_number, value
В настоящее время поддерживаются каналы преобразования, Vector2D и значения с плавающей запятой регулятора каркаса
Целевая скорость последовательности останется без изменений

`` /Script/RigMapperEditor.RigMapperEditorSubsystem:ConvertCsvToControlRigSection ``

## `` RigMapperEditorSubsystem:ConvertCsvToControlRigSectionNew ``

Импортировать CSV-файл в секцию регулятора каркаса в новом видеоряде, переназначая его с помощью заданных определений
В первой строке CSV-файла должен появиться следующий заголовок: curve_name, frame_number, value
В настоящее время поддерживаются каналы преобразования, Vector2D и значения с плавающей запятой регулятора каркаса

`` /Script/RigMapperEditor.RigMapperEditorSubsystem:ConvertCsvToControlRigSectionNew ``

