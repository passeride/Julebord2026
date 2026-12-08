FROM python:3.12-slim
WORKDIR /opt/mealie
RUN pip install --no-cache-dir 'mcp==1.26.0'
COPY client.py server.py ./
USER 10001:10001
CMD ["python", "server.py"]
