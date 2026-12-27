plugins {
    alias(libs.plugins.kotlin.jvm)
    alias(libs.plugins.serialization)
}
kotlin {
    compilerOptions { allWarningsAsErrors.set(true); jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17) }
}
/* Os programas e o desenho do braço são os mesmos arquivos do PC e da documentação. */
sourceSets.main { resources { srcDir("../../programas"); include("*.json") } }
java { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
dependencies {
    implementation(libs.json)
    testImplementation(libs.junit)
    testImplementation(libs.zxing)
}

/* Os testes conversam com o programa real de cada placa, compilado para o computador: a T2 e a T3, que também lê o músculo. Precisa de gcc, cmake e ninja. */
val executavel = if (System.getProperty("os.name").startsWith("Windows")) ".exe" else ""
val firmware = file("../../firmware/t2")
val placaViva = firmware.resolve("build/pc/placa_viva$executavel")
val preparaPlacaViva by tasks.registering(Exec::class) {
    workingDir = firmware
    commandLine("cmake", "--preset", "pc")
}
val compilaPlacaViva by tasks.registering(Exec::class) {
    dependsOn(preparaPlacaViva)
    workingDir = firmware
    commandLine("cmake", "--build", "--preset", "pc", "--target", "placa_viva")
}
val firmwareT3 = file("../../firmware/t3")
val placaVivaT3 = firmwareT3.resolve("build/pc/placa_viva_t3$executavel")
val preparaPlacaVivaT3 by tasks.registering(Exec::class) {
    workingDir = firmwareT3
    commandLine("cmake", "--preset", "pc")
}
val compilaPlacaVivaT3 by tasks.registering(Exec::class) {
    dependsOn(preparaPlacaVivaT3)
    workingDir = firmwareT3
    commandLine("cmake", "--build", "--preset", "pc", "--target", "placa_viva_t3")
}
/* A cópia pública do projeto ainda não traz firmware/t3. Sem a pasta, os testes que falam com a T3 ficam de fora, e o Gradle diz quais. */
val temT3 = firmwareT3.isDirectory
tasks.test {
    dependsOn(compilaPlacaViva)
    inputs.files(placaViva, "../../programas/LISTA.md")
    systemProperty("placa.viva", placaViva.path)
    if (temT3) {
        dependsOn(compilaPlacaVivaT3)
        inputs.files(placaVivaT3)
        systemProperty("placa.viva.t3", placaVivaT3.path)
    } else {
        val fora = listOf("AcasoLeitorTest", "AprenderTest", "EscutaCorrenteTest", "EscutaTest", "LeitorIgualTest", "LeituraPerdaTest", "PlacaT3Test", "SemLeitorTest.leitura*")
        filter { fora.forEach { excludeTestsMatching("*.$it") } }
        doFirst { logger.warn("Falta a pasta firmware/t3: não rodaram ${fora.joinToString()}.") }
    }
    systemProperty("acaso.minutos", providers.gradleProperty("acaso").getOrElse("5"))
    maxParallelForks = 4                                       /* cada classe de teste abre a sua placa simulada */
    testLogging { exceptionFormat = org.gradle.api.tasks.testing.logging.TestExceptionFormat.FULL }
}
tasks.register<JavaExec>("placaNaRede") {
    description = "Placa simulada em tempo real, em 127.0.0.1:7700 (celular) e 7701 (comandos). Com -Pt3, a que lê o músculo."
    val t3 = providers.gradleProperty("t3").isPresent
    if (t3) check(temT3) { "Falta a pasta firmware/t3: a cópia pública do projeto ainda não a traz." }
    dependsOn(if (t3) compilaPlacaVivaT3 else compilaPlacaViva)
    classpath = sourceSets.test.get().runtimeClasspath
    mainClass.set("br.fes.nucleo.PlacaNaRedeKt")
    if (t3) systemProperty("placa.viva.t3", placaVivaT3.path) else systemProperty("placa.viva", placaViva.path)
    systemProperty("stdout.encoding", "UTF-8"); systemProperty("stdin.encoding", "UTF-8")
    standardInput = System.`in`
}
