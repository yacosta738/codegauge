package com.acme;

import static org.junit.jupiter.api.Assertions.assertEquals;

import org.junit.jupiter.api.Test;

class FixtureTest {
    @Test
    void coversFixtureMethod() {
        assertEquals(42, new Fixture().covered());
    }
}