#include "AtlasDumpCommandlet.h"
#include "Modules/ModuleManager.h"
#include "UObject/UObjectIterator.h"
#include "UObject/UnrealType.h"
#include "Serialization/JsonWriter.h"
#include "Misc/Paths.h"
#include "HAL/FileManager.h"
IMPLEMENT_MODULE(FDefaultModuleImpl, AtlasReflection)
int32 UAtlasDumpCommandlet::Main(const FString&) {
    TUniquePtr<FArchive> File(IFileManager::Get().CreateFileWriter(*(FPaths::ProjectSavedDir()/TEXT("reflection.jsonl"))));
    if (!File) return 1;
    const auto Write = [&](const FString& S) {
        FTCHARToUTF8 Utf8(*S); File->Serialize((void*)Utf8.Get(),Utf8.Length());
        uint8 End = 10; File->Serialize(&End,1);
    };
    for (TObjectIterator<UFunction> It; It; ++It) {
        UFunction* Fn = *It;
        FString S;
        auto J = TJsonWriterFactory<TCHAR,TCondensedJsonPrintPolicy<TCHAR>>::Create(&S);
        J->WriteObjectStart();
        J->WriteValue(TEXT("path"), Fn->GetPathName());
        J->WriteValue(TEXT("flags"), (double)(uint32)Fn->FunctionFlags);
        J->WriteValue(TEXT("tooltip"), Fn->GetMetaData(TEXT("ToolTip")));
        J->WriteValue(TEXT("category"), Fn->GetMetaData(TEXT("Category")));
        J->WriteValue(TEXT("display"), Fn->GetMetaData(TEXT("DisplayName")));
        J->WriteArrayStart(TEXT("parameters"));
        for (TFieldIterator<FProperty> P(Fn,EFieldIteratorFlags::ExcludeSuper); P; ++P) {
            if (!P->HasAnyPropertyFlags(CPF_Parm)) continue;
            J->WriteObjectStart();
            J->WriteValue(TEXT("name"), P->GetName());
            FString Extended;
            FString Type = P->GetCPPType(&Extended);
            J->WriteValue(TEXT("type"), Type+Extended);
            J->WriteValue(TEXT("return"), P->HasAnyPropertyFlags(CPF_ReturnParm));
            J->WriteValue(TEXT("out"), P->HasAnyPropertyFlags(CPF_OutParm));
            J->WriteValue(TEXT("reference"), P->HasAnyPropertyFlags(CPF_ReferenceParm));
            J->WriteValue(TEXT("const"), P->HasAnyPropertyFlags(CPF_ConstParm));
            J->WriteValue(TEXT("default"), Fn->GetMetaData(*(TEXT("CPP_Default_")+P->GetName())));
            J->WriteObjectEnd();
        }
        J->WriteArrayEnd();
        J->WriteObjectEnd(); J->Close(); Write(S);
    }
    File->Close();
    return File->IsError() ? 2 : 0;
}
