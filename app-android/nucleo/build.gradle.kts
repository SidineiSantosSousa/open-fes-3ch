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

/* Os testes conversam com o programa real da placa, compilado para o computador. Precisa de gcc, cmake e ninja. */
val firmware = file("../../firmware/t2")
val placaViva = firmware.resolve("build/pc/placa_viva" + if (System.getProperty("os.name").startsWith("Windows")) ".exe" else "")
val preparaPlacaViva by tasks.registering(Exec::class) {
    workingDir = firmware
    commandLine("cmake", "--preset", "pc")
}
val compilaPlacaViva by tasks.registering(Exec::class) {
    dependsOn(preparaPlacaViva)
    workingDir = firmware
    commandLine("cmake", "--build", "--preset", "pc", "--target", "placa_viva")
}
tasks.test {
    dependsOn(compilaPlacaViva)
    inputs.files(placaViva, "../../programas/LISTA.md")
    systemProperty("placa.viva", placaViva.path)
    systemProperty("acaso.minutos", providers.gradleProperty("acaso").getOrElse("5"))
    maxParallelForks = 4                                       /* cada classe de teste abre a sua placa simulada */
    testLogging { exceptionFormat = org.gradle.api.tasks.testing.logging.TestExceptionFormat.FULL }
}
tasks.register<JavaExec>("placaNaRede") {
    description = "Placa simulada em tempo real, em 127.0.0.1:7700 (celular) e 7701 (comandos)."
    dependsOn(compilaPlacaViva)
    classpath = sourceSets.test.get().runtimeClasspath
    mainClass.set("br.fes.nucleo.PlacaNaRedeKt")
    systemProperty("placa.viva", placaViva.path)
    systemProperty("stdout.encoding", "UTF-8"); systemProperty("stdin.encoding", "UTF-8")
    standardInput = System.`in`
}
