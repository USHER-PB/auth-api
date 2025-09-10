document.getElementById('registrationForm').addEventListener('submit', async function(event) {
    event.preventDefault();

    const username = document.getElementById('username').value;
    const password = document.getElementById('password').value;

    try {
        const response = await fetch('http://localhost:8000/register', {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json'
            },
            body: JSON.stringify({ user: username, password: password })
        });

        const messageElement = document.getElementById('message');
        if (response.ok) {
            messageElement.style.color = 'green';
            messageElement.textContent = 'Registration successful!';
        } else {
            messageElement.style.color = 'red';
            messageElement.textContent = 'Registration failed. Please try again.';
        }
    } catch (error) {
        console.error('Error:', error);
        document.getElementById('message').textContent = 'An error occurred. Please try again later.';
    }
    
});
document.getElementById('LoginForm').addEventListener('submit', async function(event) {
    event.preventDefault();

    const username = document.getElementById('username').value;
    const password = document.getElementById('password').value;


    try {
        const response = await fetch('http://localhost:8000/login', {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json'
            },
            body: JSON.stringify({ user: username, password: password })
        });

        const messageElement = document.getElementById('message');
        if (response.ok) {
            messageElement.style.color = 'green';
            messageElement.textContent = 'Login successful!';
        } else {
            messageElement.style.color = 'red';
            messageElement.textContent = 'Login failed. Please try again.';
        }
    } catch (error) {
        console.error('Error:', error);
        document.getElementById('message').textContent = 'An error occurred. Please try again later.';
    }
});